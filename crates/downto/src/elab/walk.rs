//! The walk over the hierarchy: one path per instance, in source order,
//! under the limits of the request.
use super::block::{self, Block, ChildKind, Generic, Header, ItemKind, elab_block_query};
use super::header::{self, Actuals};
use super::{ElabIssue, ElabMetrics, ElabReport, ElabRequest, Line, code};
use crate::base::{Diagnostic, Name};
use crate::db::{Db, Project};
use crate::eval::{Contexts, Severity, Stop};
use crate::hir::{BodyId, ExprId};
use crate::index::UnitSource;
use crate::resolve::Arena;
use crate::resolve::unit_id as unit_id_of;
use std::sync::Arc;

pub(super) struct Walk<'a> {
    db: &'a dyn Db,
    project: Project,
    req: &'a ElabRequest,
    lines: Vec<Line>,
    facts: Vec<String>,
    metrics: ElabMetrics,
    diagnostics: Vec<(Arc<str>, Diagnostic)>,
}

/// What the walk still has to do, in order: visit an instance, or print a
/// line of a construct that is not elaborated.
enum Work {
    Visit(Visit),
    Line(usize, String),
}

/// An instance still to visit.
struct Visit {
    header: Header,
    path: String,
    depth: usize,
    /// The instance statement's label and the instantiated unit's names.
    label: String,
    unit: String,
}

/// A path element: a basic identifier in lower case, an extended one as
/// written (LRM 16.2.5).
pub(super) fn segment(n: &Name) -> String {
    n.to_string()
}

impl<'a> Walk<'a> {
    pub(super) fn new(db: &'a dyn Db, project: Project, req: &'a ElabRequest) -> Self {
        Self {
            db,
            project,
            req,
            lines: Vec::new(),
            facts: Vec::new(),
            metrics: ElabMetrics::default(),
            diagnostics: Vec::new(),
        }
    }

    /// Elaborate the hierarchy under the root design entity `entity`.
    pub(super) fn root(&mut self, entity: UnitSource) -> Result<(), String> {
        let id = unit_id_of(self.db, entity).ok_or("the root is not a library unit")?;
        let named = self.req.architecture.as_ref().map(|a| Name::new(a));
        let arch = block::architecture(
            self.db,
            self.project,
            &id,
            named.as_ref(),
            self.req.arch_default,
        )
        .map_err(|e| format!("{}: {}", e.code, e.message))?;
        let arch_name = unit_id_of(self.db, arch)
            .and_then(|i| i.secondary)
            .map_or_else(|| "?".to_owned(), |n| segment(&n));
        let mut cxs = Contexts::default();
        let mut issues = Vec::new();
        let header = header::elaborate(
            self.db,
            self.project,
            &mut cxs,
            entity,
            arch,
            Actuals::Host(&self.req.generics),
            &mut issues,
        )?;
        let path = format!(":{}", segment(&id.primary));
        self.issues(&path, issues);
        self.visit(Visit {
            header,
            path,
            depth: 0,
            label: segment(&id.primary),
            unit: format!(
                "{}.{}({arch_name})",
                segment(&id.library),
                segment(&id.primary)
            ),
        });
        Ok(())
    }

    /// A configuration as the root: elaborated by a later slice.
    pub(super) fn pending_root(&mut self, name: &Name) {
        let path = format!(":{}", segment(name));
        self.pending(0, &path, &segment(name), "configuration");
    }

    fn pending(&mut self, depth: usize, path: &str, label: &str, kind: &'static str) {
        self.lines.push(Line {
            depth,
            text: format!("{label}: pending {kind}"),
        });
        self.facts.push(format!("pending {path} {kind}"));
        *self.metrics.pending.entry(kind).or_default() += 1;
    }

    fn issues(&mut self, path: &str, issues: impl IntoIterator<Item = ElabIssue>) {
        for i in issues {
            if i.severity == Severity::Error {
                self.metrics.diagnostics += 1;
            }
            self.diagnostics.push(i.diagnostic(self.db, path));
        }
    }

    fn limit(&mut self, arena: Arena, at: ExprId, code: &'static str, message: String, path: &str) {
        self.issues(
            path,
            [ElabIssue {
                arena,
                expr: at,
                code,
                severity: Severity::Error,
                message,
                related: None,
            }],
        );
    }

    /// Visit an instance and every instance under it, depth first in
    /// source order, with an explicit stack. The limit on instances counts
    /// every instance admitted; once it is reached, no further instance is
    /// elaborated, and the first one refused is diagnosed.
    fn visit(&mut self, root: Visit) {
        let mut admitted = 1;
        let mut stopped = false;
        let mut stack = vec![Work::Visit(root)];
        while let Some(w) = stack.pop() {
            let v = match w {
                Work::Visit(v) => v,
                Work::Line(depth, text) => {
                    self.lines.push(Line { depth, text });
                    continue;
                }
            };
            self.metrics.instances += 1;
            let b: Arc<Block> = elab_block_query(
                self.db,
                self.project,
                v.header.clone(),
                self.req.arch_default,
            );
            self.instance(&v, &b);
            let depth = v.depth + 1;
            // An instance whose generic has no value, after an error
            // reported for it, elaborates nothing beneath it: whatever
            // depends on that value would only repeat the error.
            let failed = v
                .header
                .generics
                .iter()
                .any(|(_, g)| matches!(g, Generic::Value(Err(Stop::Failed))));
            if failed && (!b.children.is_empty() || b.processes > 0) {
                self.lines.push(Line {
                    depth,
                    text: "statements: not elaborated, a generic has no value".to_owned(),
                });
                continue;
            }
            let carena = Arena::Body(BodyId::Concurrent(v.header.arch));
            let mut next = Vec::new();
            for (i, c) in b.children.iter().enumerate() {
                let label = segment(&c.label);
                let path = format!("{}:{label}", v.path);
                self.issues(
                    &path,
                    b.issues
                        .iter()
                        .filter(|(o, _)| *o == Some(i as u32))
                        .map(|(_, x)| x.clone()),
                );
                match &c.kind {
                    ChildKind::Instance {
                        header,
                        library,
                        entity,
                        arch,
                    } => {
                        if depth > self.req.max_depth {
                            self.limit(
                                carena,
                                c.at,
                                code::DEPTH,
                                format!(
                                    "this instance is at depth {depth}, deeper than the limit of {}",
                                    self.req.max_depth
                                ),
                                &path,
                            );
                            next.push(Work::Line(depth, format!("{label}: not elaborated")));
                            continue;
                        }
                        if admitted >= self.req.max_instances {
                            if !stopped {
                                self.limit(
                                    carena,
                                    c.at,
                                    code::INSTANCES,
                                    format!(
                                        "this instance is beyond the limit of {} instances",
                                        self.req.max_instances
                                    ),
                                    &path,
                                );
                            }
                            stopped = true;
                            next.push(Work::Line(depth, format!("{label}: not elaborated")));
                            continue;
                        }
                        admitted += 1;
                        next.push(Work::Visit(Visit {
                            header: header.clone(),
                            path,
                            depth,
                            label,
                            unit: format!(
                                "{}.{}({})",
                                segment(library),
                                segment(entity),
                                segment(arch)
                            ),
                        }));
                    }
                    ChildKind::Pending(kind) => {
                        self.facts.push(format!("pending {path} {kind}"));
                        *self.metrics.pending.entry(kind).or_default() += 1;
                        next.push(Work::Line(depth, format!("{label}: pending {kind}")));
                    }
                    ChildKind::Failed => {
                        next.push(Work::Line(depth, format!("{label}: not elaborated")));
                    }
                }
            }
            if b.processes > 0 {
                next.push(Work::Line(
                    depth,
                    format!("processes: {} pending", b.processes),
                ));
                *self.metrics.pending.entry("process").or_default() += b.processes;
            }
            stack.extend(next.into_iter().rev());
        }
    }

    fn instance(&mut self, v: &Visit, b: &Block) {
        let path = &v.path;
        self.lines.push(Line {
            depth: v.depth,
            text: format!("{}: {}", v.label, v.unit),
        });
        // `ENTITY(ARCH)`, without the library (decision 0030).
        let entity = v.unit.split_once('.').map_or(v.unit.as_str(), |(_, r)| r);
        self.facts.push(format!("scope {path}"));
        self.facts.push(format!("instance {path} {entity}"));
        self.issues(
            path,
            b.issues
                .iter()
                .filter(|(o, _)| o.is_none())
                .map(|(_, x)| x.clone()),
        );
        self.metrics.unknown_generics += b.unknown_generics;
        for it in &b.items {
            let name = segment(&it.name);
            let word = match it.kind {
                ItemKind::Generic => {
                    self.metrics.generics += 1;
                    "generic"
                }
                ItemKind::Port => {
                    self.metrics.ports += 1;
                    "port"
                }
                ItemKind::Signal => {
                    self.metrics.signals += 1;
                    "signal"
                }
                ItemKind::Constant => "constant",
            };
            self.lines.push(Line {
                depth: v.depth + 1,
                text: format!("{word} {name} {}", it.text),
            });
            match it.kind {
                ItemKind::Generic => {
                    if let Some(f) = &it.fact {
                        self.facts.push(format!("generic {path} {name} {f}"));
                    }
                }
                ItemKind::Port => {
                    if let Some(f) = &it.fact {
                        self.facts.push(format!("port {path} {name} {f}"));
                    }
                }
                ItemKind::Signal => self.facts.push(format!("signal {path} {name}")),
                ItemKind::Constant => {}
            }
            if let Some(bounds) = &it.bounds {
                self.facts.push(format!("bounds {path} {name} {bounds}"));
            }
        }
    }

    pub(super) fn finish(mut self) -> ElabReport {
        self.facts.sort();
        self.facts.dedup();
        ElabReport {
            eval: Default::default(),
            diagnostics: self.diagnostics,
            lines: self.lines,
            facts: self.facts,
            metrics: self.metrics,
        }
    }
}
