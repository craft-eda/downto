//! The parameters whose values shape a subprogram: those a subtype or loop
//! range of its body depends on (DS-10), directly, through a constant or
//! through a parameter that shapes what it calls.
use super::*;
use crate::eval::Cx;
use crate::hir::{Actual as HirActual, Assoc, BodyId, Expr as HirExpr, ExprId as Hir, ListKind};
use crate::infer::{Fact, Via};
use crate::resolve::{Def, Res};
use crate::ty::Overload;

/// The attributes of an object that its subtype gives, and not its value.
const OF_SUBTYPE: [&str; 9] = [
    "left",
    "right",
    "high",
    "low",
    "length",
    "ascending",
    "range",
    "reverse_range",
    "subtype",
];

/// What is known of the bodies asked for so far.
#[derive(Default)]
pub(super) struct Shaping {
    known: FastMap<BodyId, Rc<[bool]>>,
    contexts: eval::Contexts,
}

/// What a body reads: itself and the subprograms declared in it.
struct Reader {
    parameters: FastMap<DeclKey, usize>,
    /// The initial value of each constant declared in it.
    constants: FastMap<DeclKey, (Arena, Hir)>,
    /// The parameters found to shape it.
    shaping: Vec<bool>,
    /// The expressions looked at for that.
    seen: FastSet<(Arena, Hir)>,
}

/// The argument of a call: the body that has the call, and the expression.
type Argument = (usize, Arena, Hir);

impl Build<'_> {
    /// Whether the value of each parameter of the subprogram with the body
    /// `body` is part of its call shape.
    pub(super) fn shaping(&mut self, body: BodyId) -> R<Rc<[bool]>> {
        if let Some(s) = self.shaping.known.get(&body) {
            return Ok(s.clone());
        }
        // Every body that can be called from here.
        let mut order = vec![body];
        let mut met: FastSet<BodyId> = order.iter().copied().collect();
        let mut readers: Vec<Reader> = Vec::new();
        let mut arguments: FastMap<(BodyId, usize), Vec<Argument>> = FastMap::default();
        // What shapes: a parameter, or the parameters an argument reads.
        let mut roots: Vec<Argument> = Vec::new();
        while let Some(&b) = order.get(readers.len()) {
            let at = readers.len();
            let (reader, calls, own) = self.reader(b)?;
            readers.push(reader);
            roots.extend(own.into_iter().map(|(a, x)| (at, a, x)));
            for (callee, i, arena, x) in calls {
                match self.shaping.known.get(&callee) {
                    Some(s) if s.get(i) == Some(&true) => roots.push((at, arena, x)),
                    Some(_) => {}
                    None => {
                        arguments
                            .entry((callee, i))
                            .or_default()
                            .push((at, arena, x));
                        if met.insert(callee) {
                            order.push(callee);
                        }
                    }
                }
            }
        }
        while let Some((at, arena, x)) = roots.pop() {
            for i in self.shaped_by(&mut readers[at], arena, x) {
                roots.extend(arguments.remove(&(order[at], i)).into_iter().flatten());
            }
        }
        for (b, r) in order.iter().zip(readers) {
            self.shaping.known.insert(*b, r.shaping.into());
        }
        match self.shaping.known.get(&body) {
            Some(s) => Ok(s.clone()),
            None => broken("a subprogram body is not looked at"),
        }
    }

    fn cx(&mut self, arena: Arena) -> Rc<Cx> {
        self.shaping.contexts.get(self.db, self.project, arena)
    }

    /// The body `b` as far as its parameters go, the arguments of the calls
    /// in it by callee and position, and the expressions its subtypes and
    /// loop ranges are made of.
    #[allow(clippy::type_complexity)]
    fn reader(
        &mut self,
        b: BodyId,
    ) -> R<(Reader, Vec<(BodyId, usize, Arena, Hir)>, Vec<(Arena, Hir)>)> {
        let own = self.parameter_keys(b)?;
        let mut r = Reader {
            shaping: vec![false; own.len()],
            parameters: own.into_iter().zip(0..).collect(),
            constants: FastMap::default(),
            seen: FastSet::default(),
        };
        let (mut calls, mut roots) = (Vec::new(), Vec::new());
        let mut bodies = vec![b];
        while let Some(b) = bodies.pop() {
            let arena = Arena::Body(b);
            let source = self.source(arena);
            let Items::Body(body) = &source.items else {
                return broken("a body has no statements");
            };
            for (i, data) in body.decl_data.iter().enumerate() {
                let decl = body.locals.decl(DeclId(i as u32));
                let key = source.table.key(DeclId(i as u32));
                match data {
                    DeclData::Object { subtype, init } => {
                        roots.push((arena, *subtype));
                        if let (DeclKind::Constant { .. }, Some(x), Some(k)) =
                            (&decl.kind, init, key)
                        {
                            r.constants.insert(k.clone(), (arena, *x));
                        }
                    }
                    DeclData::Subtype(x)
                    | DeclData::Parameter(x)
                    | DeclData::Alias {
                        subtype: Some(x), ..
                    } => roots.push((arena, *x)),
                    DeclData::Type(t) => {
                        let mut list = Vec::new();
                        type_parts(t, &mut list);
                        roots.extend(list.into_iter().map(|x| (arena, x)));
                    }
                    _ => {}
                }
                if let (
                    DeclKind::Subprogram {
                        form: hir::SubprogramForm::Body,
                        ..
                    },
                    hir::Src::Ast(ast),
                ) = (&decl.kind, &decl.src)
                {
                    bodies.push(BodyId::Subprogram(b.unit(), *ast));
                }
            }
            let typed = crate::infer::infer_arena(self.db, self.project, arena);
            for (i, x) in body.exprs.iter().enumerate() {
                let e = Hir(i as u32);
                let Some(Fact::Typed(t)) = typed.fact(e) else {
                    continue;
                };
                let Via::Overload(o @ Overload::Decl(_)) = &t.via else {
                    continue;
                };
                let positional = |x: &Hir| Assoc {
                    formal: None,
                    actual: HirActual::Expr(*x),
                };
                let args = match x {
                    HirExpr::Apply { args, .. } => args.clone(),
                    HirExpr::Unary { operand, .. } => vec![positional(operand)],
                    HirExpr::Binary { lhs, rhs, .. } => vec![positional(lhs), positional(rhs)],
                    _ => continue,
                };
                let callee = elab::denoted(
                    self.db,
                    self.project,
                    o,
                    None,
                    &FastMap::default(),
                    &|_, _| {},
                );
                let Some(SubActual::Declared(k)) = callee else {
                    continue;
                };
                if self.library_of(&k).is_some() {
                    continue;
                }
                let k = k.uninstantiated();
                let Some(callee) =
                    crate::ir::subprogram_body_query(self.db, self.project, k.clone())
                else {
                    continue;
                };
                let names = self.parameter_keys(callee)?;
                for (at, a) in args.iter().enumerate() {
                    let i = match a.formal.map(|f| body.expr(f)) {
                        None => Some(at),
                        Some(HirExpr::Name(n)) => names.iter().position(|k| k.name == *n),
                        Some(_) => None,
                    };
                    if let (Some(i), HirActual::Expr(x)) = (i, &a.actual) {
                        calls.push((callee, i, arena, *x));
                    }
                }
            }
        }
        Ok((r, calls, roots))
    }

    /// The parameters of `r` whose values `x` depends on that were not found
    /// before.
    fn shaped_by(&mut self, r: &mut Reader, arena: Arena, x: Hir) -> Vec<usize> {
        let mut found = Vec::new();
        let mut todo = vec![(arena, x)];
        while let Some((arena, x)) = todo.pop() {
            if !r.seen.insert((arena, x)) {
                continue;
            }
            self.db.note_steps("design shaping", 1);
            let cx = self.cx(arena);
            let e = cx.expr_ref(x);
            if let Some(Res::Def(Def::Decl(k))) = cx.res_of(x) {
                if let Some(&i) = r.parameters.get(k) {
                    if !std::mem::replace(&mut r.shaping[i], true) {
                        found.push(i);
                    }
                    continue;
                }
                if let Some(at) = r.constants.get(k) {
                    todo.push(*at);
                    continue;
                }
            }
            let mut parts = Vec::new();
            match e {
                HirExpr::Subtype(s) => {
                    if let Some(c) = &s.constraint {
                        constraint_parts(c, &mut parts);
                    }
                }
                HirExpr::Attribute {
                    designator: Some(n),
                    ..
                } if OF_SUBTYPE.contains(&n.as_str()) => {}
                e => hir::expr_children(e, &mut parts),
            }
            todo.extend(parts.into_iter().map(|x| (arena, x)));
        }
        found
    }

    /// The parameters that the specification of the body `b` declares.
    pub(super) fn parameter_keys(&mut self, b: BodyId) -> R<Vec<DeclKey>> {
        let scope = hir::body_scope(self.db, b);
        let arena = scope.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
        let source = self.source(arena);
        let Some(d) = scope.decl else {
            return broken("a subprogram body has no specification");
        };
        let list = source.tree().interface_decls(d, ListKind::Parameter);
        // One without a name is an error.
        Ok(list
            .into_iter()
            .filter_map(|p| source.table.key(p).cloned())
            .collect())
    }
}

/// The expressions of a constraint.
fn constraint_parts(c: &hir::Constraint, out: &mut Vec<Hir>) {
    let mut todo = vec![c];
    while let Some(c) = todo.pop() {
        match c {
            hir::Constraint::Range(x) => out.push(*x),
            hir::Constraint::Array { index, element } => {
                out.extend(index.iter().flatten());
                todo.extend(element.as_deref());
            }
            hir::Constraint::Record(list) => todo.extend(list.iter().filter_map(|f| f.1.as_ref())),
        }
    }
}

/// The expressions of a type definition; those of a record are with its
/// elements.
fn type_parts(t: &hir::TypeDef, out: &mut Vec<Hir>) {
    match t {
        hir::TypeDef::Range(x) | hir::TypeDef::Physical(x) | hir::TypeDef::Access(x) => {
            out.push(*x);
        }
        hir::TypeDef::Array { indices, element } => {
            for i in indices {
                if let hir::Index::Constrained(x) = i {
                    out.push(*x);
                }
            }
            out.push(*element);
        }
        _ => {}
    }
}
