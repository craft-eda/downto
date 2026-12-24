//! Positioned views over a green tree. Cloning is a reference count increment.
use super::SyntaxKind;
use super::green::{GreenElement, GreenNode, GreenToken};
use crate::Kind;
use std::fmt;
use std::ops::Range;
use std::sync::Arc;

#[derive(Clone)]
pub struct SyntaxNode(Arc<NodeData>);

struct NodeData {
    green: Arc<GreenNode>,
    parent: Option<SyntaxNode>,
    offset: usize,
}

// A node deep in a long operator chain keeps a long parent chain alive.
impl Drop for NodeData {
    fn drop(&mut self) {
        let mut parent = self.parent.take();
        while let Some(node) = parent {
            // Usually other views share the parent, and it outlives this
            // one: drop the reference without trying to take the parent.
            if Arc::strong_count(&node.0) > 1 {
                return;
            }
            parent = match Arc::try_unwrap(node.0) {
                Ok(mut data) => data.parent.take(),
                Err(_) => None,
            };
        }
    }
}

impl SyntaxNode {
    pub fn new_root(green: Arc<GreenNode>) -> Self {
        Self(Arc::new(NodeData {
            green,
            parent: None,
            offset: 0,
        }))
    }
    /// A view of `green` at `offset` without its ancestors, for reading
    /// its own subtree only.
    pub(crate) fn detached(green: Arc<GreenNode>, offset: usize) -> Self {
        Self(Arc::new(NodeData {
            green,
            parent: None,
            offset,
        }))
    }
    pub fn kind(&self) -> SyntaxKind {
        self.0.green.kind()
    }
    pub fn green(&self) -> &Arc<GreenNode> {
        &self.0.green
    }
    /// Byte range in the source, including interior trivia.
    pub fn text_range(&self) -> Range<usize> {
        self.0.offset..self.0.offset + self.0.green.text_len()
    }
    pub fn parent(&self) -> Option<SyntaxNode> {
        self.0.parent.clone()
    }
    pub fn ancestors(&self) -> impl Iterator<Item = SyntaxNode> {
        std::iter::successors(Some(self.clone()), SyntaxNode::parent)
    }
    pub fn children_with_tokens(&self) -> impl Iterator<Item = SyntaxElement> + '_ {
        let mut offset = self.0.offset;
        self.0
            .green
            .children()
            .iter()
            .enumerate()
            .map(move |(index, child)| {
                let at = offset;
                offset += child.text_len();
                match child {
                    GreenElement::Node(green) => {
                        SyntaxElement::Node(SyntaxNode(Arc::new(NodeData {
                            green: green.clone(),
                            parent: Some(self.clone()),
                            offset: at,
                        })))
                    }
                    GreenElement::Token(_) => SyntaxElement::Token(SyntaxToken {
                        parent: self.clone(),
                        index,
                        offset: at,
                    }),
                }
            })
    }
    /// The child node whose range contains `range`, found without building
    /// views of the children it skips.
    pub fn child_containing(&self, range: &Range<usize>) -> Option<SyntaxNode> {
        let green = &self.0.green;
        let base = self.0.offset;
        if range.start < base {
            return None;
        }
        // Only the children around the range can contain it; a node with
        // many children finds them by binary search.
        let around = green.children_around(range.start - base, range.end.saturating_sub(base));
        let mut offset = base + green.child_start(around.start);
        for child in &green.children()[around] {
            let at = offset;
            offset += child.text_len();
            if let GreenElement::Node(green) = child
                && at <= range.start
                && range.end <= offset
            {
                return Some(SyntaxNode(Arc::new(NodeData {
                    green: green.clone(),
                    parent: Some(self.clone()),
                    offset: at,
                })));
            }
            if at > range.start {
                return None;
            }
        }
        None
    }
    /// Direct child nodes. A view is made for each child node only: the
    /// tokens between them are skipped without one.
    pub fn children(&self) -> impl Iterator<Item = SyntaxNode> + '_ {
        let mut offset = self.0.offset;
        self.0.green.children().iter().filter_map(move |child| {
            let at = offset;
            offset += child.text_len();
            match child {
                GreenElement::Node(green) => Some(SyntaxNode(Arc::new(NodeData {
                    green: green.clone(),
                    parent: Some(self.clone()),
                    offset: at,
                }))),
                GreenElement::Token(_) => None,
            }
        })
    }
    /// Direct child tokens, including trivia and missing markers. The child
    /// nodes between them are skipped without making views of them.
    pub fn child_tokens(&self) -> impl Iterator<Item = SyntaxToken> + '_ {
        let mut offset = self.0.offset;
        self.0
            .green
            .children()
            .iter()
            .enumerate()
            .filter_map(move |(index, child)| {
                let at = offset;
                offset += child.text_len();
                match child {
                    GreenElement::Token(_) => Some(SyntaxToken {
                        parent: self.clone(),
                        index,
                        offset: at,
                    }),
                    GreenElement::Node(_) => None,
                }
            })
    }
    /// Preorder over this node and all descendants, without recursion.
    pub fn preorder(&self) -> impl Iterator<Item = WalkEvent> {
        let mut stack = vec![Step::Enter(SyntaxElement::Node(self.clone()))];
        std::iter::from_fn(move || {
            let step = stack.pop()?;
            Some(match step {
                Step::Enter(SyntaxElement::Node(node)) => {
                    stack.push(Step::Leave(node.clone()));
                    // The children in reverse on the stack itself, without a
                    // list of their own.
                    let first = stack.len();
                    stack.extend(node.children_with_tokens().map(Step::Enter));
                    stack[first..].reverse();
                    WalkEvent::Enter(SyntaxElement::Node(node))
                }
                Step::Enter(token) => WalkEvent::Enter(token),
                Step::Leave(node) => WalkEvent::Leave(node),
            })
        })
    }
    pub fn descendants(&self) -> impl Iterator<Item = SyntaxNode> {
        // Nodes alone in preorder, without views of the tokens between them.
        let mut stack = vec![self.clone()];
        std::iter::from_fn(move || {
            let node = stack.pop()?;
            let first = stack.len();
            stack.extend(node.children());
            stack[first..].reverse();
            Some(node)
        })
    }
    /// All tokens in source order, including trivia and missing markers.
    pub fn tokens(&self) -> impl Iterator<Item = SyntaxToken> {
        // A cursor per entered node: its next child and that child's
        // offset. Views are made only of the nodes entered, as they are
        // reached.
        let mut stack = vec![(self.clone(), 0usize, self.0.offset)];
        std::iter::from_fn(move || {
            loop {
                let (node, index, offset) = stack.last_mut()?;
                let Some(child) = node.0.green.children().get(*index) else {
                    stack.pop();
                    continue;
                };
                let at = *offset;
                let i = *index;
                *index += 1;
                *offset += child.text_len();
                match child {
                    GreenElement::Token(_) => {
                        return Some(SyntaxToken {
                            parent: node.clone(),
                            index: i,
                            offset: at,
                        });
                    }
                    GreenElement::Node(green) => {
                        let view = SyntaxNode(Arc::new(NodeData {
                            green: green.clone(),
                            parent: Some(node.clone()),
                            offset: at,
                        }));
                        stack.push((view, 0, at));
                    }
                }
            }
        })
    }
    /// Non-trivia tokens in source order, excluding missing markers.
    pub fn significant_tokens(&self) -> impl Iterator<Item = SyntaxToken> {
        self.tokens()
            .filter(|t| !t.kind().is_trivia() && !t.is_missing())
    }
    pub fn first_significant_token(&self) -> Option<SyntaxToken> {
        self.significant_tokens().next()
    }
    /// The exact source text covered by this node.
    pub fn text(&self) -> String {
        let mut text = String::with_capacity(self.0.green.text_len());
        for token in self.tokens() {
            text.push_str(token.text());
        }
        text
    }
    /// The first child node of `kind`, made without views of the children
    /// before it.
    pub fn first_child_of(&self, kind: SyntaxKind) -> Option<SyntaxNode> {
        let mut offset = self.0.offset;
        for child in self.0.green.children() {
            let at = offset;
            offset += child.text_len();
            if let GreenElement::Node(green) = child
                && green.kind() == kind
            {
                return Some(SyntaxNode(Arc::new(NodeData {
                    green: green.clone(),
                    parent: Some(self.clone()),
                    offset: at,
                })));
            }
        }
        None
    }
    pub fn first_token_of(&self, kind: Kind) -> Option<SyntaxToken> {
        self.child_tokens().find(|t| t.kind() == kind)
    }
    /// Whether a token of `kind` is a direct child of the node.
    pub fn has_token(&self, kind: Kind) -> bool {
        self.0
            .green
            .children()
            .iter()
            .any(|c| matches!(c, GreenElement::Token(t) if t.kind() == kind))
    }
    /// Whether this subtree contains an error node or a missing marker.
    pub fn has_errors(&self) -> bool {
        self.preorder().any(|e| match e {
            WalkEvent::Enter(SyntaxElement::Node(n)) => {
                matches!(n.kind(), SyntaxKind::Error | SyntaxKind::Missing)
            }
            WalkEvent::Enter(SyntaxElement::Token(t)) => {
                t.is_missing() || t.kind() == Kind::Invalid
            }
            WalkEvent::Leave(_) => false,
        })
    }
}

impl PartialEq for SyntaxNode {
    fn eq(&self, other: &Self) -> bool {
        self.0.offset == other.0.offset && self.0.green == other.0.green
    }
}
impl Eq for SyntaxNode {}

impl fmt::Debug for SyntaxNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}@{:?}", self.kind(), self.text_range())
    }
}

#[derive(Clone)]
pub struct SyntaxToken {
    parent: SyntaxNode,
    index: usize,
    offset: usize,
}

impl SyntaxToken {
    fn green(&self) -> &GreenToken {
        match &self.parent.0.green.children()[self.index] {
            GreenElement::Token(t) => t,
            GreenElement::Node(_) => unreachable!("token index"),
        }
    }
    pub fn kind(&self) -> Kind {
        self.green().kind()
    }
    pub fn text(&self) -> &str {
        self.green().text()
    }
    pub fn text_range(&self) -> Range<usize> {
        self.offset..self.offset + self.text().len()
    }
    pub fn is_missing(&self) -> bool {
        self.green().is_missing()
    }
    pub fn parent(&self) -> SyntaxNode {
        self.parent.clone()
    }
}

impl PartialEq for SyntaxToken {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && self.parent == other.parent
    }
}
impl Eq for SyntaxToken {}

impl fmt::Debug for SyntaxToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?}@{:?} {:?}",
            self.kind(),
            self.text_range(),
            self.text()
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyntaxElement {
    Node(SyntaxNode),
    Token(SyntaxToken),
}

impl SyntaxElement {
    pub fn into_node(self) -> Option<SyntaxNode> {
        match self {
            SyntaxElement::Node(n) => Some(n),
            SyntaxElement::Token(_) => None,
        }
    }
    pub fn into_token(self) -> Option<SyntaxToken> {
        match self {
            SyntaxElement::Token(t) => Some(t),
            SyntaxElement::Node(_) => None,
        }
    }
    pub fn text_range(&self) -> Range<usize> {
        match self {
            SyntaxElement::Node(n) => n.text_range(),
            SyntaxElement::Token(t) => t.text_range(),
        }
    }
}

enum Step {
    Enter(SyntaxElement),
    Leave(SyntaxNode),
}

pub enum WalkEvent {
    Enter(SyntaxElement),
    Leave(SyntaxNode),
}
