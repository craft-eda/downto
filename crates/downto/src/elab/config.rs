//! Configurations (LRM 3.4, 7.3.2, 14.2, 14.5.2): a configuration
//! declaration as the root, as the entity aspect of a binding indication
//! and as the instantiated unit of a component instantiation statement; and
//! the block configurations and component configurations it holds.
//!
//! A block configuration applies to the block of a design entity, to a
//! block statement, or to the blocks a generate statement represents, and
//! its configuration items to the blocks and component instances
//! immediately within that block (3.4.2). Each block configuration is
//! carried by the [`Conf`] of the block it applies to: the header of a
//! design entity holds the one that applies to its block, so the query of
//! the design entity elaborates its statement part under it, and an
//! implicit block configuration is the absence of one.
//!
//! A component configuration with a binding indication implies a
//! configuration specification of its instances, elaborated after every
//! declaration of the block (3.4.3, 14.5.2). For an instance that a
//! configuration specification of the block binds already, that binding
//! indication is incremental (7.3.2.1): it may rebind generics and bind
//! ports left open, and an entity aspect in it must name the same design
//! entity or configuration. A component configuration without a binding
//! indication leaves the binding of the block, or the default binding of an
//! unbound instance (3.4.3, 7.3.3). A block configuration nested in a
//! component configuration needs the instances fully bound, all to one
//! design entity, and names its architecture (3.4.2, 3.4.3).
use super::block::Elab;
use super::{ElabIssue, code};
use crate::base::Name;
use crate::db::{Db, Project};
use crate::eval::{Contexts, Env, Ev, Severity, Stop, Value};
use crate::hir::{self, Binding, ExprId, Instances, ItemTree, Owner, RegionData, RegionId};
use crate::index::{self, Expect, UnitLookup, UnitSource};
use crate::ir::FastMap;
use crate::resolve::{Arena, DeclKey, Def, Res};
use std::rc::Rc;
use std::sync::Arc;

/// A block configuration that applies to a block: the configuration
/// declaration and the region of the block configuration in its item tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Conf {
    pub unit: UnitSource,
    pub region: RegionId,
}

/// The names of one configuration declaration and what they denote.
pub(super) struct ConfUnit {
    pub(super) tree: Arc<ItemTree>,
    pub(super) data: Arc<hir::DeclExprs>,
    pub(super) res: FastMap<ExprId, Res>,
}

impl ConfUnit {
    pub(super) fn new(db: &dyn Db, project: Project, unit: UnitSource) -> Self {
        let arena = Arena::Unit(unit);
        let resolved = crate::ty::narrowed(db, project, arena);
        let mut res: FastMap<ExprId, Res> = FastMap::default();
        for u in &resolved.uses {
            if let crate::resolve::Site::Expr(a, e) = &u.site
                && *a == arena
            {
                res.entry(*e).or_insert_with(|| u.res.clone());
            }
        }
        Self {
            tree: hir::item_tree(db, unit),
            data: hir::decl_exprs(db, unit),
            res,
        }
    }
}

/// The generate specification of a block configuration (LRM 3.4.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Spec {
    /// None.
    Whole,
    /// An alternative label.
    Alternative(Name),
    /// A discrete range or an expression.
    Index(ExprId),
    /// A name that name resolution reported.
    Unresolved,
}

/// A block configuration immediately within a block configuration.
#[derive(Debug, Clone)]
pub(super) struct BlockItem {
    pub(super) region: RegionId,
    pub(super) label: Name,
    pub(super) spec: Spec,
}

/// A component configuration immediately within a block configuration.
#[derive(Debug, Clone)]
pub(super) struct CompItem {
    pub(super) region: RegionId,
    pub(super) instances: Instances,
    /// The component its component specification names.
    pub(super) component: Option<DeclKey>,
    pub(super) binding: Option<Binding>,
    /// The block configuration nested in it.
    pub(super) block: Option<RegionId>,
}

/// The configuration items of one block configuration, in order.
#[derive(Debug, Default)]
pub(super) struct Items {
    pub(super) blocks: Vec<BlockItem>,
    pub(super) comps: Vec<CompItem>,
}

fn items_of(cu: &ConfUnit, region: RegionId) -> Items {
    let mut out = Items::default();
    for r in cu.tree.children(region) {
        match &cu.tree.region(r).owner {
            Owner::BlockConfiguration {
                name: Some(label), ..
            } => {
                let spec = match cu.data.regions.get(r.0 as usize) {
                    Some(RegionData::BlockConfiguration { index: Some(e) }) => {
                        match (cu.data.exprs.get(e.0 as usize), cu.res.get(e)) {
                            (_, Some(Res::Def(Def::Alternative(_, l)))) => {
                                Spec::Alternative(l.clone())
                            }
                            (Some(hir::Expr::Name(_)), Some(Res::Unresolved) | None) => {
                                Spec::Unresolved
                            }
                            _ => Spec::Index(*e),
                        }
                    }
                    _ => Spec::Whole,
                };
                out.blocks.push(BlockItem {
                    region: r,
                    label: label.clone(),
                    spec,
                });
            }
            Owner::ComponentConfiguration { instances, .. } => {
                let (component, binding) = match cu.data.regions.get(r.0 as usize) {
                    Some(RegionData::ComponentConfiguration { component, binding }) => {
                        let k = match cu.res.get(component) {
                            Some(Res::Def(Def::Decl(k))) => Some(k.clone()),
                            _ => None,
                        };
                        (k, binding.clone())
                    }
                    _ => (None, None),
                };
                let block = cu
                    .tree
                    .children(r)
                    .find(|c| matches!(cu.tree.region(*c).owner, Owner::BlockConfiguration { .. }));
                out.comps.push(CompItem {
                    region: r,
                    instances: instances.clone(),
                    component,
                    binding,
                    block,
                });
            }
            _ => {}
        }
    }
    out
}

/// What a configuration declaration configures (LRM 3.4.1): the entity at
/// the root of its hierarchy, the architecture its block configuration
/// names, and that block configuration.
pub(super) struct Configured {
    pub(super) entity: UnitSource,
    pub(super) arch: Option<Name>,
    pub(super) conf: Option<Conf>,
}

/// The entity, architecture and block configuration of the configuration
/// declaration `unit`. None when its entity is missing, which name
/// resolution reports.
pub(super) fn configured(db: &dyn Db, project: Project, unit: UnitSource) -> Option<Configured> {
    let target = index::context_of(db, project, unit).target.clone()?;
    let entity = match index::lookup_unit(
        db,
        project,
        target.library,
        Expect::Entity,
        target.primary,
        None,
    ) {
        UnitLookup::Found(_, src) => src,
        _ => return None,
    };
    let tree = hir::item_tree(db, unit);
    let top = tree
        .children(ItemTree::ROOT)
        .find_map(|r| match &tree.region(r).owner {
            Owner::BlockConfiguration { name, .. } => Some((r, name.clone())),
            _ => None,
        });
    Some(match top {
        Some((region, arch)) => Configured {
            entity,
            arch,
            conf: Some(Conf { unit, region }),
        },
        None => Configured {
            entity,
            arch: None,
            conf: None,
        },
    })
}

/// The name of the architecture a block configuration names.
pub(super) fn block_name(db: &dyn Db, c: Conf) -> Option<Name> {
    match &hir::item_tree(db, c.unit)
        .regions
        .get(c.region.0 as usize)?
        .owner
    {
        Owner::BlockConfiguration { name, .. } => name.clone(),
        _ => None,
    }
}

/// The block configurations of a for generate statement, and the value or
/// values each gives, by its index among them: all values without a
/// generate specification.
#[derive(Default)]
pub(super) struct ForConfs {
    blocks: Vec<BlockItem>,
    specs: Vec<(usize, Option<crate::eval::subtype::Range>)>,
}

impl ForConfs {
    pub(super) fn is_empty(&self) -> bool {
        self.specs.is_empty()
    }
}

impl<'a> Elab<'a> {
    /// The configuration declaration `unit`, read once per query.
    pub(super) fn conf_unit(&mut self, unit: UnitSource) -> Rc<ConfUnit> {
        let (db, project) = (self.db, self.project);
        self.conf_units
            .entry(unit)
            .or_insert_with(|| Rc::new(ConfUnit::new(db, project, unit)))
            .clone()
    }

    /// The configuration items of the block configuration `c`, read once
    /// per query.
    pub(super) fn conf_items(&mut self, c: Conf) -> Rc<Items> {
        if let Some(i) = self.conf_items.get(&c) {
            return i.clone();
        }
        let cu = self.conf_unit(c.unit);
        let items = Rc::new(items_of(&cu, c.region));
        self.conf_items.insert(c, items.clone());
        items
    }

    /// A fault of a configuration item of `unit`.
    pub(super) fn conf_issue(
        unit: UnitSource,
        at: crate::eval::Loc,
        code: &'static str,
        message: String,
    ) -> ElabIssue {
        ElabIssue {
            arena: Arena::Unit(unit),
            at,
            code,
            severity: Severity::Error,
            message,
            related: None,
        }
    }

    /// The evaluator of the configuration declaration `unit`, in the
    /// environment of the block being elaborated: a generate specification
    /// sees the declarations of the block it configures (LRM 3.4.2).
    pub(super) fn conf_ev(&mut self, unit: UnitSource) -> &mut Ev<'a> {
        let (db, project) = (self.db, self.project);
        let env = self.env.clone();
        let cxs: &mut Contexts = &mut self.cxs;
        let ev = self.conf_evs.entry(unit).or_insert_with(|| {
            Ev::elaborating(db, project, Arena::Unit(unit), Rc::new(Env::default()), cxs)
        });
        ev.set_env(env);
        ev
    }

    /// The block configurations of `items` whose block specification is
    /// `label`.
    pub(super) fn blocks_named(items: &Items, label: &Name) -> Vec<BlockItem> {
        items
            .blocks
            .iter()
            .filter(|b| &b.label == label)
            .cloned()
            .collect()
    }

    /// The block configuration of a block statement labelled `label`
    /// (LRM 3.4.2): at most one, without a generate specification.
    pub(super) fn conf_of_block(
        &mut self,
        label: &Name,
        issues: &mut Vec<ElabIssue>,
    ) -> Option<Conf> {
        let c = self.conf?;
        let items = self.conf_items(c);
        let mut found = None;
        for b in Self::blocks_named(&items, label) {
            match b.spec {
                Spec::Whole => {}
                Spec::Unresolved => continue,
                Spec::Alternative(_) | Spec::Index(_) => {
                    issues.push(Self::conf_issue(
                        c.unit,
                        crate::eval::Loc::Region(b.region),
                        code::GENERATE_SPECIFICATION,
                        format!(
                            "{label} labels a block statement, so a block configuration of it has no generate specification (LRM 3.4.2)"
                        ),
                    ));
                    continue;
                }
            }
            if found.is_some() {
                issues.push(Self::conf_issue(
                    c.unit,
                    crate::eval::Loc::Region(b.region),
                    code::CONFIGURED_TWICE,
                    format!(
                        "block statement {label} has a block configuration before this one in the same block configuration (LRM 3.4.2)"
                    ),
                ));
                continue;
            }
            found = Some(Conf {
                unit: c.unit,
                region: b.region,
            });
        }
        found
    }

    /// The block configurations of a for generate statement labelled
    /// `label` whose parameter takes the values of `range`, with the values
    /// each applies to (LRM 3.4.2): all of them without a generate
    /// specification, those of a discrete range, or that of an expression,
    /// each of which must belong to `range`. None when the value of a
    /// generate specification is not known.
    pub(super) fn for_specs(
        &mut self,
        label: &Name,
        range: &crate::eval::subtype::Scalar,
        issues: &mut Vec<ElabIssue>,
    ) -> Option<ForConfs> {
        let Some(c) = self.conf else {
            return Some(ForConfs::default());
        };
        let items = self.conf_items(c);
        let blocks = Self::blocks_named(&items, label);
        let mut out = Vec::new();
        let mut unknown = false;
        for (i, b) in blocks.iter().enumerate() {
            match &b.spec {
                Spec::Whole => out.push((i, None)),
                // A name in the generate specification of a for generate
                // statement is looked up as an expression, so it denotes
                // no alternative; one that denotes nothing was reported.
                Spec::Unresolved | Spec::Alternative(_) => {}
                Spec::Index(e) => {
                    let e = *e;
                    match self.spec_range(c.unit, e, issues) {
                        Ok(r) => {
                            if !r.is_null()
                                && !(range.range.contains(&r.low().value())
                                    && range.range.contains(&r.high().value()))
                            {
                                let what = if r.low() == r.high() {
                                    "value"
                                } else {
                                    "range"
                                };
                                let shown = self.show.range(&r, range);
                                issues.push(Self::conf_issue(
                                    c.unit,
                                    crate::eval::Loc::Expr(e),
                                    code::GENERATE_VALUE,
                                    format!(
                                        "the {what} {shown} of this generate specification does not belong to the range {} of the parameter of generate statement {label} (LRM 3.4.2)",
                                        self.show.range(&range.range, range)
                                    ),
                                ));
                            }
                            out.push((i, Some(r)));
                        }
                        Err(Stop::Failed) => {}
                        Err(_) => unknown = true,
                    }
                }
            }
        }
        if unknown {
            return None;
        }
        Some(ForConfs { blocks, specs: out })
    }

    /// The values a generate specification of a for generate statement
    /// gives, as a range: that of a discrete range, or the one value of an
    /// expression.
    fn spec_range(
        &mut self,
        unit: UnitSource,
        e: ExprId,
        issues: &mut Vec<ElabIssue>,
    ) -> Result<crate::eval::subtype::Range, Stop> {
        let ev = self.conf_ev(unit);
        if !ev.is_typed(e) {
            return Err(Stop::NotStatic(crate::eval::Why::Typing));
        }
        ev.global = false;
        let is_range = match ev.expr_of(e) {
            hir::Expr::Range { .. } | hir::Expr::Subtype(_) => true,
            hir::Expr::Attribute {
                designator: Some(d),
                ..
            } => matches!(d.as_str(), "range" | "reverse_range"),
            _ => matches!(ev.fact_via(e), Some(crate::infer::Via::Range)),
        };
        let range = if is_range {
            ev.discrete_range(e).map(|s| s.range)
        } else {
            ev.expr_in(e, None)
                .and_then(|v| match crate::eval::Num::of(&v) {
                    Some(n) => Ok(crate::eval::subtype::Range {
                        left: n,
                        right: n,
                        dir: crate::eval::value::Dir::To,
                    }),
                    None => Err(Stop::NotStatic(crate::eval::Why::Unsupported)),
                })
        };
        issues.extend(
            ev.take_issues()
                .into_iter()
                .map(|i| ElabIssue::of(Arena::Unit(unit), i)),
        );
        range
    }

    /// The block configuration that applies to the block of `value` of a
    /// for generate statement labelled `label`: one of `confs`. A second
    /// one that applies to it is reported once.
    pub(super) fn for_block_conf(
        &mut self,
        label: &Name,
        confs: &ForConfs,
        value: i64,
        shown: &str,
        reported: &mut crate::base::FastSet<usize>,
        issues: &mut Vec<ElabIssue>,
    ) -> Option<Conf> {
        let c = self.conf?;
        let v = Value::Int(value);
        let mut found: Option<usize> = None;
        let blocks = &confs.blocks;
        for (i, r) in &confs.specs {
            let applies = match r {
                None => true,
                Some(r) => r.contains(&v),
            };
            if !applies {
                continue;
            }
            if found.is_some() {
                if reported.insert(*i) {
                    issues.push(Self::conf_issue(
                        c.unit,
                        crate::eval::Loc::Region(blocks[*i].region),
                        code::CONFIGURED_TWICE,
                        format!(
                            "block {label}({shown}) has a block configuration before this one in the same block configuration (LRM 3.4.2)"
                        ),
                    ));
                }
                continue;
            }
            found = Some(*i);
        }
        found.map(|i| Conf {
            unit: c.unit,
            region: blocks[i].region,
        })
    }

    /// The block configuration of the block of the alternative `chosen`,
    /// from 0, of the if or case generate statement labelled `label`
    /// (LRM 3.4.2), whose alternatives have the labels `labels`; with the
    /// checks of the generate specifications, which are made whether or
    /// not a block is generated.
    pub(super) fn alternative_conf(
        &mut self,
        label: &Name,
        case: bool,
        labels: &[Option<Name>],
        chosen: Option<usize>,
        issues: &mut Vec<ElabIssue>,
    ) -> Option<Conf> {
        let c = self.conf?;
        let items = self.conf_items(c);
        let what = if case { "case" } else { "if" };
        let mut found = None;
        let mut seen: Vec<Name> = Vec::new();
        let mut whole = false;
        for b in Self::blocks_named(&items, label) {
            let applies = match &b.spec {
                Spec::Unresolved => continue,
                Spec::Index(_) => {
                    issues.push(Self::conf_issue(
                        c.unit,
                        crate::eval::Loc::Region(b.region),
                        code::GENERATE_SPECIFICATION,
                        format!(
                            "{label} labels an {what} generate statement, so the generate specification of a block configuration of it is an alternative label (LRM 3.4.2)"
                        ),
                    ));
                    continue;
                }
                Spec::Whole if case => {
                    issues.push(Self::conf_issue(
                        c.unit,
                        crate::eval::Loc::Region(b.region),
                        code::GENERATE_SPECIFICATION,
                        format!(
                            "{label} labels a case generate statement, so a block configuration of it names an alternative label (LRM 3.4.2)"
                        ),
                    ));
                    continue;
                }
                Spec::Whole if labels.first().is_some_and(Option::is_some) => {
                    issues.push(Self::conf_issue(
                        c.unit,
                        crate::eval::Loc::Region(b.region),
                        code::GENERATE_SPECIFICATION,
                        format!(
                            "the first condition of if generate statement {label} has an alternative label, so a block configuration of it names an alternative label (LRM 3.4.2)"
                        ),
                    ));
                    continue;
                }
                // Without a generate specification, the block of the first
                // condition, when it is TRUE.
                Spec::Whole => {
                    if whole {
                        issues.push(Self::conf_issue(
                            c.unit,
                            crate::eval::Loc::Region(b.region),
                            code::CONFIGURED_TWICE,
                            format!(
                                "if generate statement {label} has a block configuration without a generate specification before this one in the same block configuration (LRM 3.4.2)"
                            ),
                        ));
                        continue;
                    }
                    whole = true;
                    chosen == Some(0)
                }
                Spec::Alternative(a) => {
                    if seen.contains(a) {
                        issues.push(Self::conf_issue(
                            c.unit,
                            crate::eval::Loc::Region(b.region),
                            code::CONFIGURED_TWICE,
                            format!(
                                "alternative {a} of generate statement {label} has a block configuration before this one in the same block configuration (LRM 3.4.2)"
                            ),
                        ));
                        continue;
                    }
                    seen.push(a.clone());
                    chosen
                        .and_then(|i| labels.get(i))
                        .is_some_and(|l| l.as_ref() == Some(a))
                }
            };
            if applies && found.is_none() {
                found = Some(Conf {
                    unit: c.unit,
                    region: b.region,
                });
            }
        }
        found
    }

    /// The component configuration of the instance labelled `label` of
    /// component `comp` (LRM 3.4.3): one whose instantiation list names the
    /// label, or is `all`, or is `others` when neither a configuration
    /// specification of the block (`spec_bound`) nor one a component
    /// configuration before it implies identifies the instance (7.3.1,
    /// 14.5.2). A second one that applies is reported.
    pub(super) fn comp_conf(
        &mut self,
        label: &Name,
        comp: &DeclKey,
        spec_bound: bool,
        issues: &mut Vec<ElabIssue>,
    ) -> Option<(UnitSource, CompItem)> {
        let c = self.conf?;
        let items = self.conf_items(c);
        let mut found: Option<CompItem> = None;
        let mut before: Vec<&Name> = Vec::new();
        let mut all = false;
        for item in &items.comps {
            let same = item.component.as_ref() == Some(comp);
            let applies = same
                && match &item.instances {
                    Instances::List(ls) => ls.iter().any(|l| l.as_ref() == Some(label)),
                    Instances::All => true,
                    Instances::Others => !spec_bound && !all && !before.contains(&label),
                };
            match &item.instances {
                Instances::List(ls) => before.extend(ls.iter().flatten()),
                Instances::All if same => all = true,
                _ => {}
            }
            if !applies {
                continue;
            }
            if found.is_some() {
                issues.push(Self::conf_issue(
                    c.unit,
                    crate::eval::Loc::Region(item.region),
                    code::CONFIGURED_TWICE,
                    format!(
                        "this component configuration applies to instance {label} of component {}, which a component configuration before it in the same block configuration configures already (LRM 3.4.2, 3.4.3)",
                        comp.name
                    ),
                ));
                continue;
            }
            found = Some(item.clone());
        }
        found.map(|f| (c.unit, f))
    }
}
