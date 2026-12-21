//! Immutable, position-independent tree storage.
//!
//! A green node knows its kind, its text length and its children. It does not
//! know its parent or its offset, so identical subtrees could be shared. Tokens
//! own their spelling, which makes the tree self-contained: concatenating the
//! token texts in order reproduces the source exactly.
use super::SyntaxKind;
use crate::Kind;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GreenToken {
    kind: Kind,
    /// Empty only for a zero-width marker of an expected but absent token.
    text: Box<str>,
}

impl GreenToken {
    pub fn new(kind: Kind, text: &str) -> Self {
        Self {
            kind,
            text: text.into(),
        }
    }
    pub fn kind(&self) -> Kind {
        self.kind
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    /// A zero-width placeholder inserted by recovery. Every lexed token is nonempty.
    pub fn is_missing(&self) -> bool {
        self.text.is_empty()
    }
}

#[derive(Debug, Clone)]
pub enum GreenElement {
    Node(Arc<GreenNode>),
    Token(GreenToken),
}

impl GreenElement {
    pub fn text_len(&self) -> usize {
        match self {
            GreenElement::Node(n) => n.text_len(),
            GreenElement::Token(t) => t.text.len(),
        }
    }
}

#[derive(Debug)]
pub struct GreenNode {
    kind: SyntaxKind,
    len: usize,
    children: Box<[GreenElement]>,
    /// For a node with many children, the end offset of each child relative
    /// to the node, so that a child is found by binary search.
    ends: Option<Box<[usize]>>,
}

/// Children above which a node keeps the end offsets of its children.
const INDEXED_CHILDREN: usize = 16;

impl GreenNode {
    pub fn new(kind: SyntaxKind, children: Vec<GreenElement>) -> Self {
        let mut len = 0;
        let mut ends = Vec::new();
        let indexed = children.len() > INDEXED_CHILDREN;
        for child in &children {
            len += child.text_len();
            if indexed {
                ends.push(len);
            }
        }
        Self {
            kind,
            len,
            children: children.into_boxed_slice(),
            ends: indexed.then(|| ends.into_boxed_slice()),
        }
    }
    pub fn kind(&self) -> SyntaxKind {
        self.kind
    }
    pub fn text_len(&self) -> usize {
        self.len
    }
    pub fn children(&self) -> &[GreenElement] {
        &self.children
    }
    /// The indexes of the children that may contain `start..end`, given
    /// relative to the node: those that start at or before `start` and end
    /// at or after `end`, in order. Without an index, all children.
    pub fn children_around(&self, start: usize, end: usize) -> std::ops::Range<usize> {
        let Some(ends) = &self.ends else {
            return 0..self.children.len();
        };
        // Ends are nondecreasing, and so are starts: child `i` starts at
        // `ends[i - 1]`.
        let first = ends.partition_point(|&e| e < end);
        let last = match ends.split_last() {
            Some((_, init)) => 1 + init.partition_point(|&e| e <= start),
            None => 0,
        };
        first..last.max(first)
    }
    /// The offset of child `index` relative to the node.
    pub fn child_start(&self, index: usize) -> usize {
        match (&self.ends, index) {
            (_, 0) => 0,
            (Some(ends), i) => ends[i - 1],
            (None, i) => self.children[..i].iter().map(GreenElement::text_len).sum(),
        }
    }
}

// Long operator chains nest deeply. Drop and compare without recursion.
impl Drop for GreenNode {
    fn drop(&mut self) {
        let mut stack: Vec<Arc<GreenNode>> = Vec::new();
        let take = |children: &mut Box<[GreenElement]>, stack: &mut Vec<Arc<GreenNode>>| {
            for child in std::mem::take(children).into_vec() {
                if let GreenElement::Node(n) = child {
                    stack.push(n);
                }
            }
        };
        take(&mut self.children, &mut stack);
        while let Some(node) = stack.pop() {
            if let Ok(mut node) = Arc::try_unwrap(node) {
                take(&mut node.children, &mut stack);
            }
        }
    }
}

impl PartialEq for GreenNode {
    fn eq(&self, other: &Self) -> bool {
        let mut stack = vec![(self, other)];
        while let Some((a, b)) = stack.pop() {
            if std::ptr::eq(a, b) {
                continue;
            }
            if a.kind != b.kind || a.len != b.len || a.children.len() != b.children.len() {
                return false;
            }
            for pair in a.children.iter().zip(b.children.iter()) {
                match pair {
                    (GreenElement::Node(x), GreenElement::Node(y)) => stack.push((x, y)),
                    (GreenElement::Token(x), GreenElement::Token(y)) if x == y => {}
                    _ => return false,
                }
            }
        }
        true
    }
}
impl Eq for GreenNode {}

/// Builds a green tree from a well-nested sequence of start, token and finish calls.
#[derive(Default)]
pub struct GreenBuilder {
    parents: Vec<(SyntaxKind, usize)>,
    children: Vec<GreenElement>,
}

impl GreenBuilder {
    pub fn start_node(&mut self, kind: SyntaxKind) {
        self.parents.push((kind, self.children.len()));
    }
    pub fn token(&mut self, kind: Kind, text: &str) {
        self.children
            .push(GreenElement::Token(GreenToken::new(kind, text)));
    }
    pub fn finish_node(&mut self) {
        let (kind, first) = self.parents.pop().expect("balanced finish_node");
        let children = self.children.split_off(first);
        self.children
            .push(GreenElement::Node(Arc::new(GreenNode::new(kind, children))));
    }
    pub fn finish(mut self) -> Arc<GreenNode> {
        assert!(self.parents.is_empty(), "unfinished nodes");
        assert_eq!(self.children.len(), 1, "exactly one root");
        match self.children.pop() {
            Some(GreenElement::Node(root)) => root,
            _ => unreachable!("root is a node"),
        }
    }
}
