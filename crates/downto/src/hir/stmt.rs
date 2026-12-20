//! Bodies: the statements, local declarations and expressions of one
//! executable owner.
use super::expr::{Assoc, Choice, DeclData, Expr, ExprId};
use super::tree::{DeclId, ItemTree, RegionId};
use crate::base::Name;
use crate::index::{FileAstId, UnitSource};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StmtId(pub u32);

/// An executable owner. Ids are AST ids, so they survive edits elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyId {
    /// The statement part of an entity or architecture, including nested
    /// blocks and generates but not processes.
    Concurrent(UnitSource),
    Process(UnitSource, FileAstId),
    /// A subprogram body, at any depth: in a unit, a protected type body, a
    /// process or another subprogram.
    Subprogram(UnitSource, FileAstId),
}

impl BodyId {
    pub fn unit(self) -> UnitSource {
        match self {
            Self::Concurrent(u) | Self::Process(u, _) | Self::Subprogram(u, _) => u,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Body {
    /// Local declarations. The root region has owner [`super::Owner::Body`];
    /// for loops add child regions. Empty for a concurrent body, whose
    /// declarations are in the unit's item tree.
    pub locals: ItemTree,
    /// Expressions of the local declarations, parallel to `locals.decls`.
    pub decl_data: Vec<DeclData>,
    pub exprs: Vec<Expr>,
    pub stmts: Vec<Stmt>,
    /// The statements of the body in order.
    pub top: Vec<StmtId>,
    /// The sensitivity list of a process.
    pub sensitivity: Option<Sensitivity>,
}

impl Body {
    pub fn expr(&self, id: ExprId) -> &Expr {
        &self.exprs[id.0 as usize]
    }
    pub fn stmt(&self, id: StmtId) -> &Stmt {
        &self.stmts[id.0 as usize]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Sensitivity {
    All,
    List(Vec<ExprId>),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Stmt {
    pub label: Option<Name>,
    /// `postponed`, for concurrent statements.
    pub postponed: bool,
    pub kind: StmtKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StmtKind {
    Wait {
        on: Vec<ExprId>,
        until: Option<ExprId>,
        timeout: Option<ExprId>,
    },
    Assert {
        condition: ExprId,
        report: Option<ExprId>,
        severity: Option<ExprId>,
    },
    Report {
        message: ExprId,
        severity: Option<ExprId>,
    },
    /// Sequential and concurrent signal assignments in every form.
    SignalAssign {
        target: ExprId,
        guarded: bool,
        delay: Option<Delay>,
        value: Waveforms,
    },
    Force {
        target: ExprId,
        mode: Option<ForceMode>,
        value: Values,
    },
    Release {
        target: ExprId,
        mode: Option<ForceMode>,
    },
    VariableAssign {
        target: ExprId,
        value: Values,
    },
    /// A procedure call, sequential or concurrent.
    Call(ExprId),
    If {
        branches: Vec<(Option<ExprId>, Vec<StmtId>)>,
    },
    Case {
        matching: bool,
        selector: ExprId,
        alternatives: Vec<(Vec<Choice>, Vec<StmtId>)>,
    },
    Loop {
        scheme: Scheme,
        body: Vec<StmtId>,
    },
    Next {
        label: Option<Name>,
        condition: Option<ExprId>,
    },
    Exit {
        label: Option<Name>,
        condition: Option<ExprId>,
    },
    Return(Option<ExprId>),
    Null,
    /// A process; its declarations and statements are `BodyId::Process`.
    Process {
        ast: FileAstId,
    },
    Block {
        region: RegionId,
        guard: Option<ExprId>,
        generic_map: Option<Vec<Assoc>>,
        port_map: Option<Vec<Assoc>>,
        body: Vec<StmtId>,
    },
    Instance {
        unit: InstantiatedUnit,
        generic_map: Option<Vec<Assoc>>,
        port_map: Option<Vec<Assoc>>,
    },
    /// `label : name ;`: a component instantiation or a procedure call.
    InstanceOrCall(ExprId),
    ForGenerate {
        region: RegionId,
        /// The parameter declaration in the item tree.
        parameter: Option<DeclId>,
        body: Vec<StmtId>,
    },
    IfGenerate {
        alternatives: Vec<(Option<ExprId>, RegionId, Vec<StmtId>)>,
    },
    CaseGenerate {
        selector: ExprId,
        alternatives: Vec<(Vec<Choice>, RegionId, Vec<StmtId>)>,
    },
    /// A PSL directive, kept as tokens by the parser.
    Psl,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Delay {
    Transport,
    Inertial { reject: Option<ExprId> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ForceMode {
    In,
    Out,
}

/// `unaffected` or waveform elements `value [after time]`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Waveform {
    Unaffected,
    Elements(Vec<(ExprId, Option<ExprId>)>),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Waveforms {
    Simple(Waveform),
    /// `w when c else w when c else w`; the last condition may be absent.
    Conditional(Vec<(Waveform, Option<ExprId>)>),
    Selected {
        selector: ExprId,
        matching: bool,
        alternatives: Vec<(Waveform, Vec<Choice>)>,
    },
}

/// The right-hand side of a variable assignment or force.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Values {
    Simple(ExprId),
    Conditional(Vec<(ExprId, Option<ExprId>)>),
    Selected {
        selector: ExprId,
        matching: bool,
        alternatives: Vec<(ExprId, Vec<Choice>)>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Scheme {
    Forever,
    While(ExprId),
    /// The loop parameter is a declaration of the loop's region in
    /// `Body::locals`; its range is that declaration's data.
    For {
        region: RegionId,
        parameter: DeclId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InstantiatedUnit {
    /// `name` or `component name`.
    Component {
        name: ExprId,
        keyword: bool,
    },
    Entity {
        name: ExprId,
        architecture: Option<Name>,
    },
    Configuration(ExprId),
}
