//! The rules of analysis for configuration specifications (LRM 7.3.1,
//! 7.3.2.1): each has an entity aspect, and one for `all` or `others`
//! instances of a component is the last for that component in its
//! declarative part.
use super::code;
use super::engine::Engine;
use super::engine::Want;
use super::model::Deferral;
use super::model::Issue;
use crate::hir::{
    Actual, Assoc, Binding, DeclData, DeclId, DeclKind, EntityAspect, Instances, ItemTree,
    RegionData, RegionId,
};
use crate::resolve::{DeclKey, Res};
use std::collections::HashMap;

impl Engine<'_> {
    pub(super) fn configuration_rules(&mut self, tree: &ItemTree) {
        // The `all` or `others` specification seen so far for each
        // component of each declarative part.
        let mut last: HashMap<(RegionId, DeclKey), &'static str> = HashMap::new();
        for (i, decl) in tree.decls.iter().enumerate() {
            let DeclKind::ConfigurationSpec { instances } = &decl.kind else {
                continue;
            };
            let d = DeclId(i as u32);
            let DeclData::ConfigurationSpec { component, binding } = self.src.decl(d).clone()
            else {
                continue;
            };
            if binding.aspect.is_none() {
                self.out.issues.push(Issue {
                    related: Vec::new(),
                    code: code::ENTITY_ASPECT,
                    expr: component,
                    message: "a configuration specification needs an entity aspect: `use entity`, \
                              `use configuration` or `use open` (LRM 7.3.2.1)"
                        .to_owned(),
                });
            }
            let Some(Res::Def(named)) = self.res.get(&component) else {
                continue;
            };
            // A name of another kind is reported by name resolution.
            let Some(k) = crate::resolve::component_of(self.db, self.project, named) else {
                continue;
            };
            let region = self.table.at.get(i).map_or(ItemTree::ROOT, |&(r, _)| r);
            if let Some(word) = last.get(&(region, k.clone())) {
                self.out.issues.push(Issue {
                    related: Vec::new(),
                    code: code::SPEC_AFTER_ALL,
                    expr: component,
                    message: format!(
                        "a configuration specification for `{word}` instances of component {} comes before this one in the same declarative part, so it is not the last for that component (LRM 7.3.1)",
                        k.name
                    ),
                });
            }
            match instances {
                Instances::All => {
                    last.insert((region, k), "all");
                }
                Instances::Others => {
                    last.insert((region, k), "others");
                }
                Instances::List(_) => {}
            }
        }
    }
}

impl Engine<'_> {
    /// The generate specification of each block configuration of a
    /// configuration declaration whose block specification names a for
    /// generate statement: a discrete range or an expression of the type of
    /// the generate parameter (LRM 3.4.2). Elaboration evaluates it to find
    /// the blocks the block configuration applies to. Other generate
    /// specifications are alternative labels, which name resolution binds,
    /// or are of a form elaboration reports.
    pub(super) fn cfg_generate_specs(&mut self, tree: &ItemTree) {
        let super::engine::Src::Unit(src) = &self.src else {
            return;
        };
        let src = src.clone();
        for i in 0..tree.regions.len() {
            let r = RegionId(i as u32);
            let Some(RegionData::BlockConfiguration { index: Some(e) }) = src.regions.get(i) else {
                continue;
            };
            let e = *e;
            let Some(k) = crate::resolve::generate_parameter(self.db, self.project, self.arena, r)
            else {
                continue;
            };
            let base = match crate::ty::decl_type(self.db, self.project, &k) {
                crate::ty::DeclTy::Object(s) if !self.unknown(&s.base) => Some(s.base.clone()),
                _ => None,
            };
            self.place = (
                crate::resolve::ScopeId {
                    arena: self.arena,
                    region: r,
                },
                crate::resolve::Pos::END,
            );
            if self.is_range(e) {
                self.range(e, base);
            } else {
                let w = base.map_or(Want::Unknown, Want::Ty);
                self.check(e, &w);
            }
        }
    }
}

impl Engine<'_> {
    /// The maps of a binding indication (LRM 7.3.2): with an entity aspect
    /// that names an entity or a configuration, the actuals of its generic
    /// map have the types of their formals; so do those of an incremental
    /// binding indication, whose formals are those of the entity `primary`
    /// of the primary binding (7.3.2.1). Without that entity they, and
    /// every port map, are deferred.
    pub(super) fn cfg_binding(
        &mut self,
        binding: &Binding,
        primary: Option<crate::index::UnitSource>,
    ) {
        let unit = match &binding.aspect {
            Some(EntityAspect::Entity { name, .. } | EntityAspect::Configuration(name)) => {
                Some(*name)
            }
            _ => None,
        };
        match (unit, &binding.generic_map) {
            (Some(name), Some(map)) => self.conc_binding_generics(name, map),
            (None, Some(map)) => match primary {
                Some(u) if binding.aspect.is_none() => {
                    self.conc_bound_generics(crate::resolve::Arena::Unit(u), ItemTree::ROOT, map)
                }
                _ => self.cfg_defer(map),
            },
            _ => {}
        }
        if let Some(map) = &binding.port_map {
            self.cfg_defer(map);
        }
    }

    fn cfg_defer(&mut self, map: &[Assoc]) {
        for a in map {
            if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
                self.defer_tree(x, Deferral::Association);
            }
        }
    }

    /// The binding indication of each component configuration of a
    /// configuration declaration, looked up at the component configuration.
    pub(super) fn cfg_bindings(&mut self, tree: &ItemTree) {
        let super::engine::Src::Unit(src) = &self.src else {
            return;
        };
        let src = src.clone();
        for i in 0..tree.regions.len() {
            let Some(RegionData::ComponentConfiguration {
                binding: Some(binding),
                ..
            }) = src.regions.get(i)
            else {
                continue;
            };
            self.place = (
                crate::resolve::ScopeId {
                    arena: self.arena,
                    region: RegionId(i as u32),
                },
                crate::resolve::Pos::END,
            );
            let primary = match binding.aspect {
                None => crate::resolve::primary_entity(
                    self.db,
                    self.project,
                    self.arena,
                    RegionId(i as u32),
                ),
                Some(_) => None,
            };
            self.cfg_binding(binding, primary);
        }
    }
}
