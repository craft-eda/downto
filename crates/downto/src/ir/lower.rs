//! Lowering of typed subprogram bodies to [`IrBody`].
use super::callee::{arena_tree, split};
use super::{Actual, Call, Dest, Gap, ImplicitCall, IrBody, Op, Param};
use crate::base::Name;
use crate::db::{Db, Project, SourceFile};
use crate::hir::{
    self, Actual as HirActual, Assoc, BinaryOp, BodyId, BodyKey, Choice, Constraint, DeclData,
    DeclId, DeclKind, Expr, ExprId, ItemTree, Mode, ObjectClass, Scheme, StmtId, StmtKind,
    SubtypeIndication, Values,
};
use crate::index::FileAstId;
use crate::infer::{Fact, Inferred, Via, infer_arena};
use crate::resolve::{Arena, DeclKey};
use crate::ty::{self, DeclTy, Overload, TypeKind};
use std::collections::HashMap;
use std::sync::Arc;

/// The lowered body `id`.
pub fn ir_body(db: &dyn Db, project: Project, id: BodyId) -> Arc<IrBody> {
    let (file, ast, key) = split(Arena::Body(id));
    ir_body_query(db, project, file, ast, key.unwrap_or(BodyKey::Concurrent))
}

#[salsa::tracked(returns(clone))]
pub fn ir_body_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Arc<IrBody> {
    db.note_execution("ir_body");
    let unit = crate::index::UnitSource {
        file,
        ast: unit_ast,
    };
    let id = match key {
        BodyKey::Concurrent => BodyId::Concurrent(unit),
        BodyKey::Process(a) => BodyId::Process(unit, a),
        BodyKey::Subprogram(a) => BodyId::Subprogram(unit, a),
    };
    Arc::new(lower_body(db, project, id))
}

/// An expression of `arena` lowered as the body of a parameterless
/// function that returns its value. With `granular`, every operand that is
/// an operation of its own is evaluated by an operation of its own before
/// the operation that uses it, so the order of operations is the
/// interpreter's rather than the direct evaluator's.
pub fn thunk(db: &dyn Db, project: Project, arena: Arena, e: ExprId, granular: bool) -> IrBody {
    let exprs = arena_exprs(db, arena);
    let mut l = Lower::new(db, project, arena, exprs);
    l.granular = granular;
    l.hoist(e);
    l.code.push(Op::Return {
        value: Some(e),
        at: StmtId(u32::MAX),
    });
    IrBody {
        arena,
        name: Name::new("thunk"),
        function: true,
        parent: arena,
        spec: None,
        enclosing: None,
        params: Vec::new(),
        slots: Vec::new(),
        slot_of: super::FastMap::default(),
        code: l.code,
    }
}

fn arena_exprs(db: &dyn Db, arena: Arena) -> Arc<[Expr]> {
    match arena {
        Arena::Unit(u) => hir::decl_exprs(db, u).exprs.clone().into(),
        Arena::Body(b) => hir::body(db, b).exprs.clone().into(),
    }
}

/// The parameters of the subprogram that `spec` of `tree` declares.
fn parameters(tree: &ItemTree, table: &crate::resolve::Table, spec: DeclId) -> Vec<Param> {
    let of = tree.parameters(spec).into_iter();
    of.filter_map(|p| {
        let (class, mode) = match tree.decl(p).kind {
            DeclKind::InterfaceObject { class, mode, .. } => (class, mode),
            _ => (ObjectClass::Constant, Mode::In),
        };
        Some(Param {
            key: table.key(p)?.clone(),
            decl: p,
            class,
            mode,
        })
    })
    .collect()
}

/// The subprogram that `key` declares without its body, for the association
/// of the parameters of a foreign one (LRM 4.3, 14.6): it has no operations.
pub fn declared(db: &dyn Db, key: &DeclKey) -> Option<IrBody> {
    let (file, ast, k) = split(key.arena);
    let table = crate::resolve::table_query(db, file, ast, k);
    let spec = table.find(key)?;
    let tree = arena_tree(db, key.arena);
    let DeclKind::Subprogram { function, .. } = tree.decl(spec).kind else {
        return None;
    };
    let params = parameters(&tree, &table, spec);
    Some(IrBody {
        arena: key.arena,
        name: key.name.clone(),
        function,
        parent: key.arena,
        spec: Some(spec),
        enclosing: match key.arena {
            Arena::Body(b) => Some(b),
            Arena::Unit(_) => None,
        },
        slots: params.iter().map(|p| p.key.clone()).collect(),
        params,
        slot_of: super::FastMap::default(),
        code: Vec::new(),
    })
}

fn lower_body(db: &dyn Db, project: Project, id: BodyId) -> IrBody {
    let arena = Arena::Body(id);
    let body = hir::body(db, id);
    let scope = hir::body_scope(db, id);
    let parent = scope.parent.map_or(Arena::Unit(id.unit()), Arena::Body);
    let parent_tree = arena_tree(db, parent);
    let (pf, pa, pk) = split(parent);
    let parent_table = crate::resolve::table_query(db, pf, pa, pk);
    let (bf, ba, bk) = split(arena);
    let table = crate::resolve::table_query(db, bf, ba, bk);
    let (name, function) = match scope.decl.map(|d| parent_tree.decl(d)) {
        Some(d) => (
            d.name.clone().unwrap_or_else(|| Name::new("?")),
            matches!(d.kind, DeclKind::Subprogram { function: true, .. }),
        ),
        None => (Name::new("?"), false),
    };
    let params = match scope.decl {
        Some(spec) => parameters(&parent_tree, &parent_table, spec),
        None => Vec::new(),
    };
    let mut slots: Vec<DeclKey> = params.iter().map(|p| p.key.clone()).collect();
    let first_local = slots.len() as u32;
    let mut slot_of = super::FastMap::default();
    for (i, k) in slots.iter().enumerate() {
        slot_of.insert(k.clone(), i as u32);
    }
    // One slot per local declaration, keyed when it has a designator.
    let mut local_slot = vec![None; body.locals.decls.len()];
    for (i, slot) in local_slot.iter_mut().enumerate() {
        if let Some(k) = table.key(DeclId(i as u32)) {
            let s = slots.len() as u32;
            slot_of.insert(k.clone(), s);
            slots.push(k.clone());
            *slot = Some(s);
        }
    }
    let _ = first_local;
    let exprs: Arc<[Expr]> = body.exprs.clone().into();
    let mut l = Lower::new(db, project, arena, exprs);
    l.local_slot = local_slot;
    l.decls(&body);
    l.stmts(&body, &body.top);
    l.code.push(if function {
        Op::NoReturn
    } else {
        Op::Return {
            value: None,
            at: StmtId(u32::MAX),
        }
    });
    IrBody {
        arena,
        name,
        function,
        parent,
        spec: scope.decl,
        enclosing: scope.parent,
        params,
        slots,
        slot_of,
        code: l.code,
    }
}

/// What remains to emit of an expression.
enum Task {
    Hoist(ExprId),
    Emit(Op),
    /// The jump of a short-circuit operator, patched by the next
    /// `Patch` that is not one of an operand's.
    Short {
        lhs: ExprId,
        on: i64,
    },
    Patch,
}

struct Loop {
    label: Option<Name>,
    nexts: Vec<usize>,
    exits: Vec<usize>,
}

struct Lower<'a> {
    db: &'a dyn Db,
    project: Project,
    exprs: Arc<[Expr]>,
    infer: Arc<Inferred>,
    conditions: HashMap<ExprId, Overload>,
    code: Vec<Op>,
    has_call: Vec<Option<bool>>,
    loops: Vec<Loop>,
    local_slot: Vec<Option<u32>>,
    granular: bool,
}

impl<'a> Lower<'a> {
    fn new(db: &'a dyn Db, project: Project, arena: Arena, exprs: Arc<[Expr]>) -> Self {
        let infer = infer_arena(db, project, arena);
        let conditions = infer.conditions.iter().cloned().collect();
        let n = exprs.len();
        Self {
            db,
            project,
            exprs,
            infer,
            conditions,
            code: Vec::new(),
            has_call: vec![None; n],
            loops: Vec::new(),
            local_slot: Vec::new(),
            granular: false,
        }
    }

    fn expr(&self, e: ExprId) -> &Expr {
        static MISSING: Expr = Expr::Missing;
        self.exprs.get(e.0 as usize).unwrap_or(&MISSING)
    }

    fn via(&self, e: ExprId) -> Option<&Via> {
        match self.infer.facts.get(e.0 as usize) {
            Some(Fact::Typed(t)) => Some(&t.via),
            _ => None,
        }
    }

    /// The simple name a formal designator is written as.
    fn formal(&self, f: ExprId) -> Option<Name> {
        match self.expr(f) {
            Expr::Name(n) => Some(n.clone()),
            _ => None,
        }
    }

    fn here(&self) -> u32 {
        self.code.len() as u32
    }

    fn patch(&mut self, at: usize, to: u32) {
        match &mut self.code[at] {
            Op::Jump(t)
            | Op::Branch { to: t, .. }
            | Op::Short { to: t, .. }
            | Op::ForStart { exit: t, .. } => *t = to,
            _ => {}
        }
    }

    /// The subprogram a call expression calls, if it is a call of a
    /// declared subprogram.
    fn callee(&self, e: ExprId) -> Option<DeclKey> {
        let Some(Via::Overload(Overload::Decl(k))) = self.via(e) else {
            return None;
        };
        let kind =
            crate::resolve::decl_kind_query(self.db, k.arena.unit().file, k.uninstantiated());
        match kind {
            Some(
                DeclKind::Subprogram { .. }
                | DeclKind::InterfaceSubprogram { .. }
                | DeclKind::Alias { .. },
            ) => {
                // An alias of an enumeration literal or of a non-subprogram
                // is no call.
                if matches!(kind, Some(DeclKind::Alias { .. }))
                    && !matches!(
                        ty::decl_type(self.db, self.project, k),
                        DeclTy::Alias(ty::AliasTy::Subprogram { .. })
                    )
                {
                    return None;
                }
                Some(k.clone())
            }
            _ => None,
        }
    }

    /// The operands of an expression, in evaluation order.
    fn children(&self, e: ExprId) -> Vec<ExprId> {
        let mut out = Vec::new();
        match self.expr(e) {
            Expr::Missing
            | Expr::Literal(_)
            | Expr::Name(_)
            | Expr::Physical { .. }
            | Expr::External { .. } => {}
            Expr::Selected { prefix, .. } => out.push(*prefix),
            Expr::Attribute { prefix, .. } => out.push(*prefix),
            Expr::Apply { prefix, args } => {
                out.push(*prefix);
                for a in args {
                    if let HirActual::Expr(x) | HirActual::Inertial(x) = a.actual {
                        out.push(x);
                    }
                }
            }
            Expr::Qualified { mark, operand } => {
                out.push(*mark);
                out.push(*operand);
            }
            Expr::Allocator(x) | Expr::Paren(x) => out.push(*x),
            Expr::Aggregate(list) => {
                for a in list {
                    for c in a.choices.iter().flatten() {
                        if let Choice::Expr(x) = c {
                            out.push(*x);
                        }
                    }
                    out.push(a.value);
                }
            }
            Expr::Unary { operand, .. } => out.push(*operand),
            Expr::Binary { lhs, rhs, .. } => {
                out.push(*lhs);
                out.push(*rhs);
            }
            Expr::Range { left, right, .. } => {
                out.push(*left);
                out.push(*right);
            }
            Expr::Subtype(ind) => indication_exprs(ind, &mut out),
        }
        out
    }

    /// Whether `e` contains a call of a declared subprogram. The tree is
    /// walked with a stack of its own, so an operand nested at any depth,
    /// as in a long chain of operators, costs no native stack.
    fn calls(&mut self, e: ExprId) -> bool {
        let known = |l: &Self, x: ExprId| l.has_call.get(x.0 as usize).copied().flatten();
        if let Some(b) = known(self, e) {
            return b;
        }
        let mut stack = vec![(e, false)];
        let mut found = false;
        while let Some((x, expanded)) = stack.pop() {
            let i = x.0 as usize;
            if !expanded {
                if x != e && known(self, x).is_some() {
                    continue;
                }
                if let Some(slot) = self.has_call.get_mut(i) {
                    // Expressions form a tree; a marker stops any malformed
                    // loop.
                    *slot = Some(false);
                }
                stack.push((x, true));
                for c in self.children(x).into_iter().rev() {
                    if known(self, c).is_none() {
                        stack.push((c, false));
                    }
                }
                continue;
            }
            let mut b = self.callee(x).is_some() || self.conditions.contains_key(&x);
            for c in self.children(x) {
                b |= known(self, c).unwrap_or(false);
            }
            if let Some(slot) = self.has_call.get_mut(i) {
                *slot = Some(b);
            }
            if x == e {
                found = b;
            }
        }
        found
    }

    /// Emit the calls `e` contains, each before the expressions that use
    /// its result. The tree is walked with a stack of what remains to
    /// emit, in the order a walk of each operand in turn emits it.
    fn hoist(&mut self, e: ExprId) {
        let mut tasks = vec![Task::Hoist(e)];
        let mut jumps: Vec<usize> = Vec::new();
        while let Some(task) = tasks.pop() {
            let e = match task {
                Task::Hoist(e) => e,
                Task::Emit(op) => {
                    self.code.push(op);
                    continue;
                }
                Task::Short { lhs, on } => {
                    jumps.push(self.code.len());
                    self.code.push(Op::Short { lhs, on, to: 0 });
                    continue;
                }
                Task::Patch => {
                    if let Some(jump) = jumps.pop() {
                        let end = self.here();
                        self.patch(jump, end);
                    }
                    continue;
                }
            };
            if !self.granular && !self.calls(e) {
                continue;
            }
            let x = self.expr(e).clone();
            if let Expr::Binary { op, lhs, rhs } = x
                && let Some(on) = self.short_circuit(e, op, lhs)
                && (self.granular || self.calls(rhs))
            {
                tasks.push(Task::Patch);
                tasks.extend(self.hole(rhs));
                tasks.extend([Task::Hoist(rhs), Task::Short { lhs, on }]);
                tasks.extend(self.hole(lhs));
                tasks.push(Task::Hoist(lhs));
                continue;
            }
            if let Some(callee) = self.callee(e) {
                let actuals = match &x {
                    Expr::Binary { lhs, rhs, .. } => {
                        Ok(vec![Actual::Value(*lhs), Actual::Value(*rhs)])
                    }
                    Expr::Unary { operand, .. } => Ok(vec![Actual::Value(*operand)]),
                    Expr::Apply { args, .. } => {
                        actuals(self.db, self.project, &callee, args, &|f| self.formal(f))
                    }
                    _ => actuals(self.db, self.project, &callee, &[], &|f| self.formal(f)),
                };
                tasks.push(Task::Emit(Op::Call(Arc::new(Call {
                    e,
                    callee,
                    actuals,
                    dest: Dest::Hole,
                }))));
                for c in self.children(e).into_iter().rev() {
                    if !matches!(self.expr(c), Expr::Name(_) | Expr::Selected { .. })
                        || self.callee(c).is_some()
                    {
                        tasks.push(Task::Hoist(c));
                    }
                }
                continue;
            }
            for c in self.children(e).into_iter().rev() {
                if self.granular && self.operand(&x, c) {
                    tasks.extend(self.hole(c));
                }
                tasks.push(Task::Hoist(c));
            }
        }
    }

    /// What evaluates `e` into its hole. A call leaves its result there itself.
    fn hole(&self, e: ExprId) -> Option<Task> {
        self.callee(e).is_none().then_some(Task::Emit(Op::Hole(e)))
    }

    /// The position a short-circuit operator stops at, for the predefined
    /// logical operators of BIT and BOOLEAN (LRM 9.2.1).
    fn short_circuit(&self, e: ExprId, op: BinaryOp, lhs: ExprId) -> Option<i64> {
        let Some(Via::Overload(Overload::Implicit(..))) = self.via(e) else {
            return None;
        };
        let Some(Fact::Typed(t)) = self.infer.facts.get(lhs.0 as usize) else {
            return None;
        };
        let def = ty::type_def(self.db, self.project, &t.ty)?;
        if !matches!(def.kind, TypeKind::Enumeration { .. }) {
            return None;
        }
        match op {
            BinaryOp::And | BinaryOp::Nand => Some(0),
            BinaryOp::Or | BinaryOp::Nor => Some(1),
            _ => None,
        }
    }

    /// Whether `c` is an operand the direct evaluator evaluates without a
    /// subtype from its context, and is itself an operation.
    fn operand(&self, parent: &Expr, c: ExprId) -> bool {
        let operation = matches!(
            self.expr(c),
            Expr::Unary { .. } | Expr::Binary { .. } | Expr::Apply { .. }
        ) || matches!(self.via(c), Some(Via::Element(_)));
        if !operation {
            return false;
        }
        match parent {
            Expr::Unary { .. } | Expr::Binary { .. } => true,
            Expr::Selected { .. } => true,
            Expr::Apply { prefix, .. } => {
                *prefix != c
                    || !matches!(
                        self.via(c),
                        Some(Via::Overload(_) | Via::Attribute(_) | Via::Conversion)
                    )
            }
            _ => false,
        }
    }

    /// A condition, with the `??` call that converts it, and a branch to a
    /// target patched later.
    fn branch(&mut self, cond: ExprId, when: bool) -> usize {
        self.hoist(cond);
        if let Some(Overload::Decl(k)) = self.conditions.get(&cond).cloned() {
            self.code.push(Op::Call(Arc::new(Call {
                e: cond,
                callee: k,
                actuals: Ok(vec![Actual::Value(cond)]),
                dest: Dest::Cond,
            })));
        }
        let at = self.code.len();
        self.code.push(Op::Branch { cond, when, to: 0 });
        at
    }

    fn jump(&mut self) -> usize {
        let at = self.code.len();
        self.code.push(Op::Jump(0));
        at
    }

    fn decls(&mut self, body: &hir::Body) {
        let root = body.locals.region(ItemTree::ROOT);
        let list: Vec<DeclId> = root
            .entries
            .iter()
            .filter_map(|e| match e.kind {
                hir::EntryKind::Decl(d) => Some(d),
                _ => None,
            })
            .collect();
        self.decl_list(&body.locals, &body.decl_data, &list);
    }

    /// Elaborate the declarations `list` of `tree` in order (LRM 14.4.2).
    fn decl_list(&mut self, tree: &ItemTree, data: &[DeclData], list: &[DeclId]) {
        for &d in list {
            let Some(slot) = self.local_slot.get(d.0 as usize).copied().flatten() else {
                continue;
            };
            let decl = tree.decl(d);
            match &decl.kind {
                DeclKind::Constant { .. }
                | DeclKind::Variable { shared: false }
                | DeclKind::File
                | DeclKind::Subtype
                | DeclKind::Alias { .. }
                | DeclKind::Type(
                    hir::TypeKind::Enumeration
                    | hir::TypeKind::Range
                    | hir::TypeKind::Physical
                    | hir::TypeKind::Array { .. }
                    | hir::TypeKind::Record
                    | hir::TypeKind::Access
                    | hir::TypeKind::File
                    | hir::TypeKind::Protected,
                ) => {
                    let mut xs = Vec::new();
                    decl_exprs(data.get(d.0 as usize), &mut xs);
                    for x in xs {
                        self.hoist(x);
                    }
                    self.code.push(Op::Decl { slot, decl: d });
                }
                // An incomplete type declaration and a protected type body
                // declare nothing evaluation keeps; the body is elaborated
                // with each object of its type (LRM 14.4.2.5).
                DeclKind::Type(hir::TypeKind::Incomplete | hir::TypeKind::ProtectedBody) => {}
                DeclKind::Variable { shared: true } => {
                    self.code.push(Op::Gap {
                        why: Gap::Object,
                        at: StmtId(u32::MAX),
                    });
                }
                DeclKind::Type(_) => self.code.push(Op::Gap {
                    why: Gap::Unsupported,
                    at: StmtId(u32::MAX),
                }),
                _ => {}
            }
        }
    }

    fn stmts(&mut self, body: &hir::Body, list: &[StmtId]) {
        for &s in list {
            self.stmt(body, s);
        }
    }

    fn stmt(&mut self, body: &hir::Body, s: StmtId) {
        let st = body.stmt(s);
        match &st.kind {
            StmtKind::Null => {}
            StmtKind::VariableAssign { target, value } => self.assign(*target, value, s),
            StmtKind::If { branches } => {
                let mut ends = Vec::new();
                for (cond, list) in branches {
                    match cond {
                        Some(c) => {
                            let skip = self.branch(*c, false);
                            self.stmts(body, list);
                            ends.push(self.jump());
                            let next = self.here();
                            self.patch(skip, next);
                        }
                        None => self.stmts(body, list),
                    }
                }
                let end = self.here();
                for j in ends {
                    self.patch(j, end);
                }
            }
            StmtKind::Case {
                matching,
                selector,
                alternatives,
            } => {
                self.hoist(*selector);
                let at = self.code.len();
                self.code.push(Op::Jump(0));
                let mut targets = Vec::new();
                let mut ends = Vec::new();
                for (choices, list) in alternatives {
                    targets.push((choices.clone(), self.here()));
                    self.stmts(body, list);
                    ends.push(self.jump());
                }
                let end = self.here();
                for j in ends {
                    self.patch(j, end);
                }
                self.code[at] = Op::Case {
                    selector: *selector,
                    matching: *matching,
                    alternatives: targets.into(),
                    at: s,
                };
            }
            StmtKind::Loop { scheme, body: list } => {
                self.loops.push(Loop {
                    label: st.label.clone(),
                    nexts: Vec::new(),
                    exits: Vec::new(),
                });
                match scheme {
                    Scheme::Forever => {
                        let top = self.here();
                        self.stmts(body, list);
                        self.finish_nexts(top);
                        self.code.push(Op::Jump(top));
                    }
                    Scheme::While(c) => {
                        let top = self.here();
                        let exit = self.branch(*c, false);
                        self.stmts(body, list);
                        self.finish_nexts(top);
                        self.code.push(Op::Jump(top));
                        if let Some(l) = self.loops.last_mut() {
                            l.exits.push(exit);
                        }
                    }
                    Scheme::For { parameter, .. } => {
                        let slot = self.local_slot.get(parameter.0 as usize).copied().flatten();
                        let range = match body.decl_data.get(parameter.0 as usize) {
                            Some(DeclData::Parameter(r)) => Some(*r),
                            _ => None,
                        };
                        match (slot, range) {
                            (Some(slot), Some(range)) => {
                                self.hoist(range);
                                let start = self.code.len();
                                self.code.push(Op::ForStart {
                                    slot,
                                    range,
                                    exit: 0,
                                });
                                let top = self.here();
                                self.stmts(body, list);
                                let next = self.here();
                                self.finish_nexts(next);
                                self.code.push(Op::ForNext { slot, body: top });
                                if let Some(l) = self.loops.last_mut() {
                                    l.exits.push(start);
                                }
                            }
                            _ => self.code.push(Op::Gap {
                                why: Gap::Unsupported,
                                at: s,
                            }),
                        }
                    }
                }
                let end = self.here();
                if let Some(l) = self.loops.pop() {
                    for j in l.exits {
                        self.patch(j, end);
                    }
                }
            }
            StmtKind::Next { label, condition } | StmtKind::Exit { label, condition } => {
                let next = matches!(st.kind, StmtKind::Next { .. });
                let skip = condition.map(|c| self.branch(c, false));
                let target = match label {
                    Some(n) => self.loops.iter().rposition(|l| l.label.as_ref() == Some(n)),
                    None => self.loops.len().checked_sub(1),
                };
                let j = self.jump();
                match target {
                    Some(i) if next => self.loops[i].nexts.push(j),
                    Some(i) => self.loops[i].exits.push(j),
                    None => {
                        self.code[j] = Op::Gap {
                            why: Gap::Unsupported,
                            at: s,
                        }
                    }
                }
                if let Some(skip) = skip {
                    let here = self.here();
                    self.patch(skip, here);
                }
            }
            StmtKind::Return(value) => {
                if let Some(v) = value {
                    self.hoist(*v);
                }
                self.code.push(Op::Return {
                    value: *value,
                    at: s,
                });
            }
            StmtKind::Assert {
                condition,
                report,
                severity,
            } => {
                let skip = self.branch(*condition, true);
                for x in [report, severity].into_iter().flatten() {
                    self.hoist(*x);
                }
                self.code.push(Op::Report {
                    message: *report,
                    severity: *severity,
                    assertion: true,
                    at: s,
                });
                let here = self.here();
                self.patch(skip, here);
            }
            StmtKind::Report { message, severity } => {
                self.hoist(*message);
                if let Some(x) = severity {
                    self.hoist(*x);
                }
                self.code.push(Op::Report {
                    message: Some(*message),
                    severity: *severity,
                    assertion: false,
                    at: s,
                });
            }
            StmtKind::Call(e) => match self.callee(*e) {
                Some(callee) => {
                    let args = match self.expr(*e) {
                        Expr::Apply { args, .. } => args.clone(),
                        _ => Vec::new(),
                    };
                    for c in self.children(*e) {
                        self.hoist(c);
                    }
                    let actuals =
                        actuals(self.db, self.project, &callee, &args, &|f| self.formal(f));
                    self.code.push(Op::Call(Arc::new(Call {
                        e: *e,
                        callee,
                        actuals,
                        dest: Dest::Discard,
                    })));
                }
                None => match self.via(*e).cloned() {
                    // DEALLOCATE, FILE_OPEN, FILE_CLOSE, READ, WRITE or
                    // FLUSH (LRM 5.4.3, 5.5.2).
                    Some(Via::Overload(Overload::Implicit(ty, index))) => {
                        let args = match self.expr(*e) {
                            Expr::Apply { args, .. } => args.clone(),
                            _ => Vec::new(),
                        };
                        for c in self.children(*e) {
                            self.hoist(c);
                        }
                        let ops = ty::implicit_ops(self.db, self.project, &ty);
                        let actuals = match ops.get(index as usize) {
                            Some(op) => implicit_actuals(&op.params, &args, &|f| self.formal(f)),
                            None => Err(Gap::Unsupported),
                        };
                        self.code.push(Op::Implicit(Arc::new(ImplicitCall {
                            e: *e,
                            ty,
                            index,
                            actuals,
                        })));
                    }
                    _ => self.code.push(Op::Gap {
                        why: Gap::Unsupported,
                        at: s,
                    }),
                },
            },
            StmtKind::Wait { .. }
            | StmtKind::SignalAssign { .. }
            | StmtKind::Force { .. }
            | StmtKind::Release { .. } => self.code.push(Op::Gap {
                why: Gap::Object,
                at: s,
            }),
            _ => self.code.push(Op::Gap {
                why: Gap::Unsupported,
                at: s,
            }),
        }
    }

    fn finish_nexts(&mut self, to: u32) {
        if let Some(l) = self.loops.last_mut() {
            let nexts = std::mem::take(&mut l.nexts);
            for j in nexts {
                self.patch(j, to);
            }
        }
    }

    fn assign(&mut self, target: ExprId, value: &Values, s: StmtId) {
        if matches!(self.expr(target), Expr::Aggregate(_)) {
            self.code.push(Op::Gap {
                why: Gap::Unsupported,
                at: s,
            });
            return;
        }
        match value {
            Values::Simple(v) => {
                self.hoist(target);
                self.hoist(*v);
                self.code.push(Op::Store { target, value: *v });
            }
            Values::Conditional(list) => {
                let mut ends = Vec::new();
                for (v, cond) in list {
                    let skip = cond.map(|c| self.branch(c, false));
                    self.hoist(target);
                    self.hoist(*v);
                    self.code.push(Op::Store { target, value: *v });
                    ends.push(self.jump());
                    if let Some(skip) = skip {
                        let here = self.here();
                        self.patch(skip, here);
                    }
                }
                let end = self.here();
                for j in ends {
                    self.patch(j, end);
                }
            }
            Values::Selected {
                selector,
                matching,
                alternatives,
            } => {
                self.hoist(*selector);
                let at = self.code.len();
                self.code.push(Op::Jump(0));
                let mut targets = Vec::new();
                let mut ends = Vec::new();
                for (v, choices) in alternatives {
                    targets.push((choices.clone(), self.here()));
                    self.hoist(target);
                    self.hoist(*v);
                    self.code.push(Op::Store { target, value: *v });
                    ends.push(self.jump());
                }
                let end = self.here();
                for j in ends {
                    self.patch(j, end);
                }
                self.code[at] = Op::Case {
                    selector: *selector,
                    matching: *matching,
                    alternatives: targets.into(),
                    at: s,
                };
            }
        }
    }
}

/// The actuals of a call by formal position: positional associations
/// first, then named ones by the formal's name; a formal without an
/// association takes its default (LRM 4.2.2.1, 6.5.7.1). A formal written
/// as a conversion, an indexed name or a slice, and an actual of a signal
/// or file parameter, are not interpreted.
pub fn actuals(
    db: &dyn Db,
    project: Project,
    callee: &DeclKey,
    args: &[Assoc],
    formal: &dyn Fn(ExprId) -> Option<Name>,
) -> Result<Vec<Actual>, Gap> {
    let profile = match ty::decl_type(db, project, callee) {
        DeclTy::Subprogram(p) => p,
        DeclTy::Alias(_) => return Err(Gap::Alias),
        _ => return Err(Gap::Call),
    };
    let mut out: Vec<Option<Actual>> = vec![None; profile.params.len()];
    let mut position = 0;
    for a in args {
        let i = match a.formal {
            None => {
                position += 1;
                position - 1
            }
            Some(f) => {
                match formal(f).and_then(|n| {
                    profile
                        .params
                        .iter()
                        .position(|p| p.name.as_ref() == Some(&n))
                }) {
                    Some(i) => i,
                    None => return Err(Gap::Unsupported),
                }
            }
        };
        let Some(p) = profile.params.get(i) else {
            return Err(Gap::Unsupported);
        };
        let actual = match (&a.actual, p.class, p.mode) {
            (HirActual::Open, _, _) => Actual::Default,
            (HirActual::Expr(x), ObjectClass::Constant, _) => Actual::Value(*x),
            (HirActual::Expr(x), ObjectClass::Variable, Mode::In) => Actual::Value(*x),
            (HirActual::Expr(x), ObjectClass::Variable, Mode::Out | Mode::Inout) => {
                Actual::Place(*x)
            }
            (_, ObjectClass::Signal, _) => return Err(Gap::Object),
            (HirActual::Expr(x), ObjectClass::File, _) => Actual::Value(*x),
            _ => return Err(Gap::Unsupported),
        };
        out[i] = Some(actual);
    }
    Ok(out
        .into_iter()
        .map(|a| a.unwrap_or(Actual::Default))
        .collect())
}

fn indication_exprs(ind: &SubtypeIndication, out: &mut Vec<ExprId>) {
    out.push(ind.mark);
    if let Some(c) = &ind.constraint {
        constraint_exprs(c, out);
    }
}

fn constraint_exprs(c: &Constraint, out: &mut Vec<ExprId>) {
    match c {
        Constraint::Range(r) => out.push(*r),
        Constraint::Array { index, element } => {
            out.extend(index.iter().flatten().copied());
            if let Some(el) = element {
                constraint_exprs(el, out);
            }
        }
        Constraint::Record(list) => {
            for (_, c) in list {
                if let Some(c) = c {
                    constraint_exprs(c, out);
                }
            }
        }
    }
}

fn decl_exprs(data: Option<&DeclData>, out: &mut Vec<ExprId>) {
    match data {
        Some(DeclData::Object { subtype, init }) => {
            out.push(*subtype);
            out.extend(init.iter().copied());
        }
        Some(DeclData::File {
            subtype,
            open_kind,
            name,
        }) => {
            out.push(*subtype);
            out.extend(open_kind.iter().copied());
            out.extend(name.iter().copied());
        }
        Some(DeclData::Subtype(x)) => out.push(*x),
        Some(DeclData::Alias {
            subtype, target, ..
        }) => {
            out.extend(subtype.iter().copied());
            out.push(*target);
        }
        _ => {}
    }
}

/// The actuals of a call of a predefined procedure, by formal position, as
/// [`actuals`] gives them for a declared one. A formal without an actual is
/// `Default`: only the OPEN_KIND of FILE_OPEN has a default, READ_MODE
/// (LRM 5.5.2).
pub fn implicit_actuals(
    params: &[ty::OpParam],
    args: &[Assoc],
    formal: &dyn Fn(ExprId) -> Option<Name>,
) -> Result<Vec<Actual>, Gap> {
    let mut out: Vec<Option<Actual>> = vec![None; params.len()];
    let mut position = 0;
    for a in args {
        let i = match a.formal {
            None => {
                position += 1;
                position - 1
            }
            Some(f) => {
                match formal(f).and_then(|n| params.iter().position(|p| n.as_str() == p.name)) {
                    Some(i) => i,
                    None => return Err(Gap::Unsupported),
                }
            }
        };
        let Some(p) = params.get(i) else {
            return Err(Gap::Unsupported);
        };
        let actual = match (&a.actual, p.class, p.mode) {
            (HirActual::Open, _, _) => Actual::Default,
            (HirActual::Expr(x), ObjectClass::Variable, Mode::Out | Mode::Inout) => {
                Actual::Place(*x)
            }
            (HirActual::Expr(x), _, _) => Actual::Value(*x),
            _ => return Err(Gap::Unsupported),
        };
        out[i] = Some(actual);
    }
    Ok(out
        .into_iter()
        .map(|a| a.unwrap_or(Actual::Default))
        .collect())
}

/// The declarations of the protected type body `d` of `arena`, lowered as
/// a body that elaborates them in order: creating an object of the type
/// runs it, and the frame it leaves holds the state of the object (LRM
/// 14.4.2.5). Each declaration with a designator has a slot, keyed by its
/// declaration, so that the methods of the type, run with this frame as
/// their enclosing frame, find it.
pub fn protected_object(db: &dyn Db, project: Project, arena: Arena, d: DeclId) -> IrBody {
    let tree = arena_tree(db, arena);
    let (file, ast, k) = split(arena);
    let table = crate::resolve::table_query(db, file, ast, k);
    let data: Vec<DeclData> = match arena {
        Arena::Unit(u) => hir::decl_exprs(db, u).decls.clone(),
        Arena::Body(b) => hir::body(db, b).decl_data.clone(),
    };
    let list: Vec<DeclId> = tree
        .decl(d)
        .region
        .map(|r| {
            tree.region(r)
                .entries
                .iter()
                .filter_map(|e| match e.kind {
                    hir::EntryKind::Decl(x) => Some(x),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    let mut slots = Vec::new();
    let mut slot_of = super::FastMap::default();
    let mut local_slot = vec![None; tree.decls.len()];
    for &x in &list {
        if let Some(key) = table.key(x) {
            let s = slots.len() as u32;
            slot_of.insert(key.clone(), s);
            slots.push(key.clone());
            local_slot[x.0 as usize] = Some(s);
        }
    }
    let mut l = Lower::new(db, project, arena, arena_exprs(db, arena));
    l.local_slot = local_slot;
    l.decl_list(&tree, &data, &list);
    l.code.push(Op::Return {
        value: None,
        at: StmtId(u32::MAX),
    });
    IrBody {
        arena,
        name: tree.decl(d).name.clone().unwrap_or_else(|| Name::new("?")),
        function: false,
        parent: arena,
        spec: None,
        enclosing: match arena {
            Arena::Body(b) => Some(b),
            Arena::Unit(_) => None,
        },
        params: Vec::new(),
        slots,
        slot_of,
        code: l.code,
    }
}
