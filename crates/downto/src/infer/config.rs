//! The rules of analysis for configuration specifications (LRM 7.3.1,
//! 7.3.2.1): each has an entity aspect, and one for `all` or `others`
//! instances of a component is the last for that component in its
//! declarative part.
use super::code;
use super::engine::Engine;
use super::engine::Want;
use super::model::Issue;
use crate::hir::{DeclData, DeclId, DeclKind, Instances, ItemTree, RegionData, RegionId};
use crate::resolve::{DeclKey, Def, Res};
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
                    code: code::ENTITY_ASPECT,
                    expr: component,
                    message: "a configuration specification needs an entity aspect: `use entity`, \
                              `use configuration` or `use open` (LRM 7.3.2.1)"
                        .to_owned(),
                });
            }
            let Some(Res::Def(Def::Decl(k))) = self.res.get(&component).cloned() else {
                continue;
            };
            let region = self.table.at.get(i).map_or(ItemTree::ROOT, |&(r, _)| r);
            if let Some(word) = last.get(&(region, k.clone())) {
                self.out.issues.push(Issue {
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
