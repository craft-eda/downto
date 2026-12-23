//! Stable identities for item-like syntax nodes.
//!
//! A [`SyntaxNode`] compares structurally, so two identical statements are
//! equal and nodes must never be map keys. [`AstIdMap`] instead gives every
//! item-like node a [`FileAstId`] derived from its parent's id, its kind, its
//! folded name or label and its ordinal among siblings with the same key.
//! Edits elsewhere in the file therefore leave the id unchanged. An
//! [`AstPtr`] locates the node again in a later tree by kind and range.
use crate::base::Name;
use crate::syntax::{GreenElement, GreenNode, SyntaxKind, SyntaxNode};
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::sync::Arc;

/// File-local id of an item-like node. Its value is a hash: it is never
/// printed and never used to order output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileAstId(u64);

/// Kind and byte range of a node, resolved by descent from the root.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AstPtr {
    pub kind: SyntaxKind,
    pub range: Range<usize>,
}

impl AstPtr {
    pub fn new(node: &SyntaxNode) -> Self {
        Self {
            kind: node.kind(),
            range: node.text_range(),
        }
    }
    /// The node this pointer denotes in `root`, if the tree still has it.
    pub fn to_node(&self, root: &SyntaxNode) -> Option<SyntaxNode> {
        let mut node = root.clone();
        loop {
            if node.kind() == self.kind && node.text_range() == self.range {
                return Some(node);
            }
            node = node.child_containing(&self.range)?;
        }
    }
}

/// Whether nodes of this kind receive an id: design units, declarations,
/// interface elements, concurrent statements, generate alternatives and
/// configuration items. Expressions and sequential statements do not.
pub fn is_item(kind: SyntaxKind) -> bool {
    use SyntaxKind as K;
    matches!(
        kind,
        K::EntityDeclaration
            | K::ArchitectureBody
            | K::PackageDeclaration
            | K::PackageBody
            | K::PackageInstantiation
            | K::ConfigurationDeclaration
            | K::ContextDeclaration
            | K::TypeDeclaration
            | K::SubtypeDeclaration
            | K::ConstantDeclaration
            | K::SignalDeclaration
            | K::VariableDeclaration
            | K::FileDeclaration
            | K::AliasDeclaration
            | K::AttributeDeclaration
            | K::AttributeSpecification
            | K::ComponentDeclaration
            | K::GroupTemplateDeclaration
            | K::GroupDeclaration
            | K::DisconnectionSpecification
            | K::ConfigurationSpecification
            | K::SubprogramDeclaration
            | K::SubprogramBody
            | K::SubprogramInstantiation
            | K::ElementDeclaration
            | K::InterfaceObjectDeclaration
            | K::InterfaceTypeDeclaration
            | K::InterfaceSubprogramDeclaration
            | K::InterfacePackageDeclaration
            | K::ProcessStatement
            | K::BlockStatement
            | K::ComponentInstantiation
            | K::AmbiguousInstantiationOrCall
            | K::ConcurrentProcedureCall
            | K::ConcurrentAssertion
            | K::ConcurrentSimpleSignalAssignment
            | K::ConcurrentConditionalSignalAssignment
            | K::ConcurrentSelectedSignalAssignment
            | K::ForGenerate
            | K::IfGenerate
            | K::IfGenerateBranch
            | K::CaseGenerate
            | K::CaseGenerateAlternative
            | K::PslDirective
            | K::BlockConfiguration
            | K::ComponentConfiguration
    )
}

/// The folded name or label that keys an item, or empty for anonymous items.
fn key_name(node: &SyntaxNode) -> String {
    use SyntaxKind as K;
    let token_name = |n: &SyntaxNode| {
        n.first_significant_token()
            .map(|t| Name::new(t.text()).as_str().to_owned())
    };
    for child in node.children() {
        let found = match child.kind() {
            K::Label | K::DefiningName => token_name(&child),
            K::IdentifierList => child
                .first_child_of(K::DefiningName)
                .and_then(|d| token_name(&d)),
            K::SubprogramSpecification => child
                .first_child_of(K::DefiningName)
                .and_then(|d| token_name(&d)),
            // A block specification is keyed by the name it configures,
            // not by its index: `for g(1)` and `for g(2)` differ only in the
            // ordinal, so editing the index keeps the id.
            K::BlockSpecification => Some(
                child
                    .significant_tokens()
                    .take_while(|t| t.kind() != crate::Kind::LeftParen)
                    .map(|t| Name::new(t.text()).as_str().to_owned())
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
            K::ComponentSpecification => Some(
                child
                    .significant_tokens()
                    .map(|t| Name::new(t.text()).as_str().to_owned())
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
            _ => None,
        };
        if let Some(name) = found {
            return name;
        }
    }
    String::new()
}

/// 64-bit FNV-1a, fixed so ids are reproducible across runs and platforms.
fn fnv(parts: &[&[u8]]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for &byte in *part {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// The id of an item before collisions are resolved: a hash of its parent's
/// id, its kind, its key name and its ordinal among siblings with that key.
fn first_id(parent: u64, kind: SyntaxKind, name: &str, ordinal: u32) -> u64 {
    let kind = format!("{kind:?}");
    fnv(&[
        &parent.to_le_bytes(),
        kind.as_bytes(),
        name.as_bytes(),
        &ordinal.to_le_bytes(),
    ])
}

impl FileAstId {
    /// The id [`AstIdMap::from_tree`] gives a design unit of node kind `kind`
    /// keyed by the folded name `name`, the `ordinal`th unit of that kind and
    /// name in its file, unless resolving a collision moved it.
    pub(crate) fn of_unit(kind: SyntaxKind, name: &str, ordinal: u32) -> Self {
        Self(first_id(0, kind, name, ordinal))
    }
}

/// Ids of the item-like nodes of one file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct AstIdMap {
    ptrs: BTreeMap<FileAstId, AstPtr>,
    ids: HashMap<AstPtr, FileAstId>,
}

impl AstIdMap {
    pub fn from_tree(root: &SyntaxNode) -> Self {
        let mut map = Self::default();
        let mut ordinals: HashMap<(u64, SyntaxKind, String), u32> = HashMap::new();
        // The nodes in preorder over the green tree, each with its offset
        // and the pointer of its nearest enclosing item. Preorder assigns
        // every enclosing item its id first.
        let mut stack: Vec<(&Arc<GreenNode>, usize, Option<AstPtr>)> =
            vec![(root.green(), root.text_range().start, None)];
        while let Some((green, offset, enclosing)) = stack.pop() {
            let ptr = AstPtr {
                kind: green.kind(),
                range: offset..offset + green.text_len(),
            };
            let item = is_item(green.kind());
            let inner = if item {
                Some(ptr.clone())
            } else {
                enclosing.clone()
            };
            let first = stack.len();
            let mut at = offset;
            for child in green.children() {
                if let GreenElement::Node(n) = child {
                    stack.push((n, at, inner.clone()));
                }
                at += child.text_len();
            }
            stack[first..].reverse();
            if !item {
                continue;
            }
            let parent = enclosing
                .and_then(|a| map.ids.get(&a).copied())
                .map_or(0, |FileAstId(id)| id);
            let node = SyntaxNode::detached(green.clone(), offset);
            let name = key_name(&node);
            let ordinal = ordinals
                .entry((parent, node.kind(), name.clone()))
                .and_modify(|n| *n += 1)
                .or_insert(0);
            let mut id = first_id(parent, node.kind(), &name, *ordinal);
            // Resolve the rare collision deterministically, in tree order.
            while id == 0 || map.ptrs.contains_key(&FileAstId(id)) {
                id = fnv(&[&id.to_le_bytes()]);
            }
            map.ptrs.insert(FileAstId(id), ptr.clone());
            map.ids.insert(ptr, FileAstId(id));
        }
        map
    }
    /// The id of an item-like node of this tree.
    pub fn id(&self, node: &SyntaxNode) -> Option<FileAstId> {
        self.ids.get(&AstPtr::new(node)).copied()
    }
    pub fn ptr(&self, id: FileAstId) -> Option<&AstPtr> {
        self.ptrs.get(&id)
    }
    pub fn len(&self) -> usize {
        self.ptrs.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ptrs.is_empty()
    }
}
