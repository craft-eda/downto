//! The rules of analysis for configuration specifications (LRM 7.3.1,
//! 7.3.2.1): each has an entity aspect, and one for `all` or `others`
//! instances of a component is the last for that component in its
//! declarative part.
use super::code;
use super::engine::Engine;
use super::model::Issue;
use crate::hir::{DeclData, DeclId, DeclKind, Instances, ItemTree, RegionId};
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
