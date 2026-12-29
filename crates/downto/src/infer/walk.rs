//! The places expressions occur: the declarations of an arena and the
//! statements of a body, each with the type its context requires.
use super::engine::{Engine, Want};
use super::model::{Deferral, Fact};
use crate::hir::{
    Actual, Assoc, Body, BodyId, Choice, DeclData, DeclId, Delay, Expr, ExprId, Index, ItemTree,
    RegionId, Scheme, StmtId, StmtKind, TypeDef as HirTypeDef, Values, Waveform, Waveforms,
};
use crate::resolve::{Arena, Pos, ScopeId};
use crate::ty::{self, AliasTy, DeclTy, Lang};

impl Engine<'_> {
    fn at(&mut self, arena: Arena, region: RegionId, pos: Pos) {
        self.place = (ScopeId { arena, region }, pos);
    }

    /// Type the expressions of every declaration of the arena.
    pub(super) fn declarations(&mut self, tree: &ItemTree, types: &[DeclTy]) {
        self.unit_instance();
        for (i, decl) in tree.decls.iter().enumerate() {
            let d = DeclId(i as u32);
            // The names of an identifier list share their expressions.
            let shared = decl.sub > 0
                && matches!(
                    self.src.decl(d),
                    DeclData::Object { .. } | DeclData::File { .. }
                );
            if shared {
                continue;
            }
            let (region, pos) = self
                .table
                .at
                .get(i)
                .copied()
                .unwrap_or((ItemTree::ROOT, Pos::END));
            self.at(self.arena, region, pos);
            let t = types.get(i).cloned().unwrap_or(DeclTy::None);
            let data = self.src.decl(d).clone();
            self.declaration(d, &data, &t);
        }
        self.declaration_rules(tree);
        self.configuration_rules(tree);
        self.cfg_generate_specs(tree);
        self.cfg_bindings(tree);
        self.prot_rules(tree, types);
    }

    fn want_of(&mut self, t: &DeclTy) -> Want {
        match t.subtype() {
            Some(s) if !self.unknown(&s.base) => Want::Ty(s.base.clone()),
            _ => Want::Unknown,
        }
    }

    fn declaration(&mut self, d: DeclId, data: &DeclData, t: &DeclTy) {
        match data {
            DeclData::None | DeclData::Mark(_) | DeclData::Group { .. } => {}
            DeclData::Object { subtype, init } => {
                self.subtype(*subtype);
                if let Some(e) = init
                    && !self.prot_init(d, *e, t)
                {
                    let w = self.want_of(t);
                    self.check(*e, &w);
                    self.dflt_check(d, *e);
                    self.object_aggregate(d, *e, t);
                }
            }
            DeclData::File {
                subtype,
                open_kind,
                name,
            } => {
                self.subtype(*subtype);
                if let Some(k) = open_kind {
                    let w = Want::Ty(self.lang_ty(Lang::FileOpenKind));
                    self.check(*k, &w);
                }
                if let Some(n) = name {
                    let w = Want::Ty(self.lang_ty(Lang::String));
                    self.check(*n, &w);
                }
            }
            DeclData::Subtype(e) => self.subtype(*e),
            DeclData::Type(def) => match def {
                HirTypeDef::Range(e) | HirTypeDef::Physical(e) => self.type_range(*e),
                HirTypeDef::Array { indices, element } => {
                    for (n, i) in indices.iter().enumerate() {
                        if let Index::Constrained(e) = i {
                            let given = match t {
                                DeclTy::Type(ty::TypeDef {
                                    kind: ty::TypeKind::Array { indices, .. },
                                    ..
                                }) => indices.get(n).map(|i| i.subtype.as_ref()),
                                _ => None,
                            };
                            let found = self.idx_discrete(*e, given.flatten());
                            if let (Some(found), Some(None)) = (found, given) {
                                self.idx_found(d, n as u32, found);
                            }
                        }
                    }
                    self.subtype(*element);
                }
                HirTypeDef::Access(e) | HirTypeDef::File(e) => self.subtype(*e),
                _ => {}
            },
            DeclData::Alias {
                subtype,
                target,
                signature,
            } => {
                if let Some(s) = subtype {
                    self.subtype(*s);
                }
                if let Some(s) = signature {
                    self.signature_attributes(s);
                }
                if let DeclTy::Alias(AliasTy::Object(_)) = t {
                    self.check(*target, &Want::Unknown);
                }
            }
            DeclData::AttributeSpec { value, .. } => {
                let w = self.attribute_type(d);
                self.check(*value, &w);
                self.attribute_aggregate(d, *value);
            }
            DeclData::Subprogram {
                generic_map,
                uninstantiated,
                ..
            }
            | DeclData::Package {
                generic_map,
                uninstantiated,
            } => {
                if let DeclData::Subprogram {
                    signature: Some(s), ..
                } = data
                {
                    self.signature_attributes(s);
                    if let Some(name) = uninstantiated {
                        self.instance_signature(*name, s);
                    }
                }
                match (uninstantiated, self.instantiated(d)) {
                    // An instantiation (LRM 4.4, 4.9).
                    (Some(u), true) => {
                        let map = generic_map.clone().unwrap_or_default();
                        self.instantiation(super::generic::Site::Decl(d), *u, &map);
                    }
                    (name, _) => {
                        // An interface package (LRM 6.5.5).
                        if let Some(u) = name {
                            self.interface_package(d, *u);
                        }
                        if let Some(map) = generic_map {
                            self.defer_map(map);
                        }
                    }
                }
            }
            DeclData::InterfaceSubprogram { default, .. } => {
                if let Some(e) = default {
                    self.interface_default(d, *e);
                }
            }
            DeclData::Disconnection { after, .. } => {
                let w = Want::Ty(self.lang_ty(Lang::Time));
                self.check(*after, &w);
            }
            DeclData::ConfigurationSpec { binding, .. } => self.cfg_binding(binding, None),
            DeclData::Parameter(e) => {
                let found = match t {
                    // Universal bounds make the parameter INTEGER (LRM
                    // 5.3.2.2), as the range alone tells.
                    DeclTy::Object(s)
                        if s.base == self.lang_ty(Lang::Integer) && self.universal_discrete(*e) =>
                    {
                        self.range(*e, None)
                    }
                    DeclTy::Object(s) if !self.unknown(&s.base) => {
                        self.range(*e, Some(s.base.clone()))
                    }
                    DeclTy::Object(s) => self.idx_discrete(*e, Some(s)),
                    _ => self.idx_discrete(*e, None),
                };
                if !matches!(t, DeclTy::Object(_))
                    && let Some(found) = found
                {
                    self.out.parameters.push((d, found.clone()));
                    if let Some(k) = self.table.key(d).cloned() {
                        self.local.insert(k, found);
                    }
                }
            }
            DeclData::Unit(e) => {
                // A secondary unit defined by a unit of another type is
                // reported by the type stage (LRM 5.2.4.1).
                let w = match t {
                    DeclTy::Unit(ty)
                        if {
                            let s = self.cands(*e);
                            self.accepts(&s, ty)
                        } =>
                    {
                        Want::Ty(ty.clone())
                    }
                    _ => Want::Unknown,
                };
                self.check(*e, &w);
            }
        }
    }

    /// The type of the attribute an attribute specification gives a
    /// value: the declaration of its designator.
    fn attribute_type(&mut self, d: DeclId) -> Want {
        let Some(name) = self.table.key(d).map(|k| k.name.clone()) else {
            return Want::Unknown;
        };
        let v = crate::resolve::resolve_name_query(
            self.db,
            self.project,
            self.place.0,
            self.place.1,
            name,
        );
        for def in v.candidates() {
            if let crate::resolve::Def::Decl(k) = def
                && let DeclTy::Attribute(s) = ty::decl_type(self.db, self.project, &k)
                && !self.unknown(&s.base)
            {
                return Want::Ty(s.base);
            }
        }
        Want::Unknown
    }

    /// The actuals of a generic or port map: left to the association
    /// slice.
    fn defer_map(&mut self, map: &[Assoc]) {
        for a in map {
            if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
                self.defer_tree(x, Deferral::Association);
            }
        }
    }

    // Statements.

    /// Type the statements of a body.
    pub(super) fn body(&mut self, id: BodyId, body: &Body) {
        let (arena, unit) = match id {
            BodyId::Concurrent(u) => (Arena::Unit(u), Arena::Unit(u)),
            _ => (self.arena, Arena::Unit(id.unit())),
        };
        let result = self.result_type(id);
        let owner = self.owner(id, body);
        let mut w = Walk {
            arena,
            unit,
            result,
            owner,
        };
        self.at(arena, ItemTree::ROOT, Pos::END);
        if let Some(crate::hir::Sensitivity::List(list)) = &body.sensitivity {
            for &e in list {
                self.check(e, &Want::Unknown);
            }
            self.process_sensitivity(&w.owner, list);
        }
        let place = self.place;
        self.statements(&mut w, body, &body.top, place);
        self.body_rules(&w.owner);
    }

    /// The result type of a function body, for its return statements.
    fn result_type(&mut self, id: BodyId) -> Option<Want> {
        let BodyId::Subprogram(u, _) = id else {
            return None;
        };
        let scope = crate::hir::body_scope(self.db, id);
        let d = scope.decl?;
        let parent = scope.parent.map_or(Arena::Unit(u), Arena::Body);
        let (file, ast, key) = super::split(parent);
        let key = crate::resolve::table_query(self.db, file, ast, key)
            .key(d)
            .cloned()?;
        match ty::decl_type(self.db, self.project, &key) {
            DeclTy::Subprogram(p) => Some(match p.result {
                Some(r) if !self.unknown(&r.base) => Want::Ty(r.base),
                Some(_) => Want::Unknown,
                None => return None,
            }),
            _ => Some(Want::Unknown),
        }
    }

    fn statements(&mut self, w: &mut Walk, body: &Body, ids: &[StmtId], place: (ScopeId, Pos)) {
        for &s in ids {
            self.place = place;
            self.statement(w, body, s, place);
        }
    }

    /// The type a target requires of its values. A deferred target
    /// defers them: its type is not known.
    fn target(&mut self, e: ExprId) -> Want {
        match self.expr(e) {
            Expr::Aggregate(_) => {
                self.defer_tree(e, Deferral::Aggregate);
                Want::Unknown
            }
            _ => match self.check(e, &Want::Unknown) {
                Some(t) if !self.unknown(&t) => Want::Ty(t),
                _ => self.deferred(e),
            },
        }
    }

    /// What an expression without a type requires of those that take
    /// their type from it.
    fn deferred(&self, e: ExprId) -> Want {
        match self.out.facts.get(e.0 as usize) {
            Some(Fact::Deferred(d)) => Want::Deferred(*d),
            _ => Want::Unknown,
        }
    }

    fn time(&mut self) -> Want {
        Want::Ty(self.lang_ty(Lang::Time))
    }

    fn statement(&mut self, w: &mut Walk, body: &Body, id: StmtId, place: (ScopeId, Pos)) {
        let Some(stmt) = body.stmts.get(id.0 as usize) else {
            return;
        };
        match &stmt.kind {
            StmtKind::Wait { on, until, timeout } => {
                for &e in on {
                    self.check(e, &Want::Unknown);
                }
                if let Some(c) = until {
                    self.condition(*c);
                }
                if let Some(t) = timeout {
                    let want = self.time();
                    self.check(*t, &want);
                }
            }
            StmtKind::Assert {
                condition,
                report,
                severity,
            } => {
                self.condition(*condition);
                self.report(*report, *severity);
            }
            StmtKind::Report { message, severity } => self.report(Some(*message), *severity),
            StmtKind::SignalAssign {
                target,
                delay,
                value,
                ..
            } => {
                let want = self.target(*target);
                if let Some(Delay::Inertial { reject: Some(r) }) = delay {
                    let t = self.time();
                    self.check(*r, &t);
                }
                self.waveforms(value, &want);
                self.assignment_aggregates(&stmt.kind);
            }
            StmtKind::Force { target, value, .. } | StmtKind::VariableAssign { target, value } => {
                let want = self.target(*target);
                self.values(value, &want);
                self.assignment_aggregates(&stmt.kind);
            }
            StmtKind::Release { target, .. } => {
                self.target(*target);
                self.assignment_aggregates(&stmt.kind);
            }
            StmtKind::Call(e) => self.procedure_call(*e),
            StmtKind::InstanceOrCall(e) => {
                let callee = match self.expr(*e) {
                    Expr::Apply { prefix, .. } => prefix,
                    _ => *e,
                };
                if matches!(
                    &*self.meaning(callee),
                    super::engine::Meaning::Callees { .. }
                ) {
                    self.procedure_call(*e);
                } else if callee == *e {
                    // `label : name ;` naming a component.
                    self.conc_bare_instance(*e);
                }
            }
            StmtKind::If { branches } => {
                for (c, b) in branches {
                    if let Some(c) = c {
                        self.place = place;
                        self.condition(*c);
                    }
                    self.statements(w, body, b, place);
                }
            }
            StmtKind::Case {
                selector,
                alternatives,
                ..
            } => {
                let sel = self.selector(*selector);
                for (choices, b) in alternatives {
                    self.place = place;
                    self.choices(choices, &sel, *selector);
                    self.statements(w, body, b, place);
                }
            }
            StmtKind::Loop { scheme, body: b } => {
                let inner = match scheme {
                    Scheme::While(c) => {
                        self.condition(*c);
                        place
                    }
                    Scheme::For { region, .. } => (
                        ScopeId {
                            arena: self.arena,
                            region: *region,
                        },
                        Pos::END,
                    ),
                    Scheme::Forever => place,
                };
                self.statements(w, body, b, inner);
            }
            StmtKind::Next { condition, .. } | StmtKind::Exit { condition, .. } => {
                if let Some(c) = condition {
                    self.condition(*c);
                }
            }
            StmtKind::Return(e) => {
                if let Some(e) = e {
                    let want = w.result.clone().unwrap_or(Want::Unknown);
                    self.check(*e, &want);
                    self.return_aggregate(*e);
                }
            }
            StmtKind::Null | StmtKind::Psl | StmtKind::Process { .. } => {}
            StmtKind::Block {
                region,
                guard,
                generic_map,
                port_map,
                body: b,
            } => {
                let inner = (
                    ScopeId {
                        arena: w.unit,
                        region: *region,
                    },
                    Pos::END,
                );
                // The guard condition and the actuals are evaluated in the
                // enclosing region (LRM 11.2, 12.3).
                self.place = place;
                if let Some(g) = guard {
                    self.condition(*g);
                }
                self.conc_block(w.unit, *region, generic_map.as_deref(), port_map.as_deref());
                self.statements(w, body, b, inner);
            }
            StmtKind::Instance {
                unit,
                generic_map,
                port_map,
            } => self.conc_instance(unit, generic_map.as_deref(), port_map.as_deref()),
            StmtKind::ForGenerate {
                region, body: b, ..
            } => {
                let inner = (
                    ScopeId {
                        arena: w.unit,
                        region: *region,
                    },
                    Pos::END,
                );
                self.statements(w, body, b, inner);
            }
            StmtKind::IfGenerate { alternatives } => {
                for (c, region, b) in alternatives {
                    if let Some(c) = c {
                        self.place = place;
                        self.condition(*c);
                    }
                    let inner = (
                        ScopeId {
                            arena: w.unit,
                            region: *region,
                        },
                        Pos::END,
                    );
                    self.statements(w, body, b, inner);
                }
            }
            StmtKind::CaseGenerate {
                selector,
                alternatives,
            } => {
                let sel = self.selector(*selector);
                for (choices, region, b) in alternatives {
                    self.place = place;
                    self.choices(choices, &sel, *selector);
                    let inner = (
                        ScopeId {
                            arena: w.unit,
                            region: *region,
                        },
                        Pos::END,
                    );
                    self.statements(w, body, b, inner);
                }
            }
        }
        self.statement_rules(&w.owner, id, &stmt.kind);
        let _ = w.arena;
    }

    fn report(&mut self, message: Option<ExprId>, severity: Option<ExprId>) {
        if let Some(m) = message {
            let w = Want::Ty(self.lang_ty(Lang::String));
            self.check(m, &w);
            self.message_aggregate(m);
        }
        if let Some(s) = severity {
            let w = Want::Ty(self.lang_ty(Lang::SeverityLevel));
            self.check(s, &w);
        }
    }

    /// A case selector: a complete context of its own (LRM 10.9).
    fn selector(&mut self, e: ExprId) -> Want {
        match self.check(e, &Want::Any) {
            Some(t) if !self.unknown(&t) => Want::Ty(t),
            _ => self.deferred(e),
        }
    }

    fn choices(&mut self, choices: &[Choice], selector: &Want, sel: ExprId) {
        for c in choices {
            let Choice::Expr(x) = c else { continue };
            match selector {
                Want::Deferred(d) => self.defer_tree(*x, *d),
                // A choice of a universal selector that is not universal
                // itself (decision 0016).
                Want::Ty(t) => match self.universal_choice(*x, t, sel) {
                    None => self.defer_tree(*x, Deferral::Disputed),
                    Some(t) if self.is_range(*x) => {
                        self.range(*x, Some(t));
                    }
                    Some(t) => {
                        self.check(*x, &Want::Ty(t));
                        self.choice_aggregate(*x, sel);
                    }
                },
                _ if self.is_range(*x) => {
                    self.range(*x, None);
                }
                w => {
                    let w = w.clone();
                    self.check(*x, &w);
                }
            }
        }
    }

    fn waveform(&mut self, wf: &Waveform, want: &Want) {
        if let Waveform::Elements(list) = wf {
            for (v, after) in list {
                // `null` in a waveform disconnects a guarded signal.
                if matches!(self.expr(*v), Expr::Literal(crate::hir::Literal::Null)) {
                    self.set_fact(*v, Fact::None);
                } else {
                    self.check(*v, want);
                }
                if let Some(a) = after {
                    let t = self.time();
                    self.check(*a, &t);
                }
            }
        }
    }

    fn waveforms(&mut self, wf: &Waveforms, want: &Want) {
        match wf {
            Waveforms::Simple(x) => self.waveform(x, want),
            Waveforms::Conditional(list) => {
                for (x, c) in list {
                    self.waveform(x, want);
                    if let Some(c) = c {
                        self.condition(*c);
                    }
                }
            }
            Waveforms::Selected {
                selector,
                alternatives,
                ..
            } => {
                let sel = self.selector(*selector);
                for (x, choices) in alternatives {
                    self.waveform(x, want);
                    self.choices(choices, &sel, *selector);
                }
            }
        }
    }

    fn values(&mut self, v: &Values, want: &Want) {
        match v {
            Values::Simple(e) => {
                self.check(*e, want);
            }
            Values::Conditional(list) => {
                for (e, c) in list {
                    self.check(*e, want);
                    if let Some(c) = c {
                        self.condition(*c);
                    }
                }
            }
            Values::Selected {
                selector,
                alternatives,
                ..
            } => {
                let sel = self.selector(*selector);
                for (e, choices) in alternatives {
                    self.check(*e, want);
                    self.choices(choices, &sel, *selector);
                }
            }
        }
    }
}

/// Where the statements of a body are typed.
struct Walk {
    /// The arena whose regions hold the body's names.
    arena: Arena,
    /// The unit's arena, which holds block and generate regions.
    unit: Arena,
    /// The result type of a function, for return statements.
    result: Option<Want>,
    /// What runs the statements, for the statement rules.
    owner: super::stmt::Owner,
}
