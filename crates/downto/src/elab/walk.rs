//! The walk over the hierarchy: one path per instance and per block, in
//! source order, under the limits of the request.
use super::block::{self, Block, ChildKind, Generic, Header, ItemKind, Region, elab_block_query};
use super::header::{self, Actuals};
use super::typed::{Cut, Node};
use super::{ElabIssue, ElabMetrics, ElabReport, ElabRequest, Line, code};
use crate::base::{Diagnostic, FastSet, Name};
use crate::db::{Db, Project};
use crate::eval::{Contexts, Env, Ev, Meter, Severity, Stop};
use crate::hir::{BodyId, ItemTree};
use crate::index::UnitSource;
use crate::ir::FastMap;
use crate::resolve::Arena;
use crate::resolve::unit_id as unit_id_of;
use std::rc::Rc;
use std::sync::Arc;

pub(super) struct Walk<'a> {
    db: &'a dyn Db,
    project: Project,
    req: &'a ElabRequest,
    lines: Vec<Line>,
    facts: Vec<String>,
    metrics: ElabMetrics,
    diagnostics: Vec<(Arc<str>, Diagnostic)>,
    /// The instances and blocks admitted under the limit, the root
    /// included.
    admitted: usize,
    /// Whether the limit was reached and reported.
    stopped: bool,
    /// The work done, by the walks before this one too, and its limit.
    pub(super) meter: Rc<Meter>,
    /// Whether an instance was refused as the limit on work was passed, and
    /// whether that was the root.
    refused: bool,
    pub(super) nothing: bool,
    /// The limit reports made so far, and those withheld beyond
    /// [`LIMIT_REPORTS`] with the first of them.
    limit_reports: usize,
    /// The faults reported so far for each generate statement of the
    /// instance being visited, each once.
    shared: FastMap<(Arena, crate::eval::Loc), FastSet<ElabIssue>>,
    withheld: usize,
    first_withheld: Option<ElabIssue>,
    first_withheld_path: String,
    /// What the external names of each instance were bound to, by path,
    /// from the walk before (LRM 8.7).
    pub(super) inputs: FastMap<Arc<str>, Arc<super::external::ExtIn>>,
    /// The object aliases of signals that library packages declare.
    pub(super) lib_aliases: Arc<[super::external::LibraryAlias]>,
    /// The values elaboration gave the declarations of library packages.
    pub(super) lib_values: crate::eval::LibValues,
    /// Every region of the hierarchy by path, for binding external names.
    pub(super) index: super::external::Index,
    root_name: Option<Name>,
    /// The header the root was elaborated with in this walk.
    root_header: Option<Header>,
    /// The subtypes of the root's ports that leave an index range open.
    root_open: super::OpenPorts,
    /// The instances met, each before those within it, for the design stage;
    /// none when it does not ask for them.
    pub(super) nodes: Option<Vec<Node>>,
}

/// The most reports of the limits on depth and instances (DT0434, DT0435)
/// one elaboration makes; the rest are counted in one closing report.
pub(super) const LIMIT_REPORTS: usize = 32;

/// What the walk still has to do, in order: visit an instance, or print a
/// line.
enum Work {
    Visit(Box<Visit>),
    Line(usize, String),
}

/// An instance still to visit.
struct Visit {
    header: Header,
    path: String,
    /// The indentation of its line, and its depth in instances below the
    /// root.
    depth: usize,
    level: usize,
    /// The instance statement's label and the instantiated unit's names.
    label: String,
    unit: String,
    /// After the unit: the component of a component instance.
    note: String,
    /// Whether an error was reported on the instance's association.
    faulty: bool,
    /// The declared signals each port of the instance is associated with,
    /// through the ports of the instances above it, by port name.
    up: Rc<Ups>,
    /// Its place in the order of elaboration of the hierarchy.
    key: Vec<u32>,
    /// The external names of its header, which the instance above bound.
    externals: Vec<super::external::ExtLine>,
    /// Its place among the instances of the node above.
    kid: Option<(u32, u32)>,
    /// Its statement; none for the root.
    at: Option<(Arena, crate::eval::Loc)>,
}

/// The declared signals the ports of an instance are associated with.
type Ups = FastMap<Name, Vec<Target>>;

/// The scalars `flo..fhi` of a port are the scalars from `alo` of the
/// signal `name` declared in the region at `path`, of subtype `sub`.
#[derive(Debug, Clone)]
struct Target {
    path: Rc<str>,
    name: Name,
    sub: Option<crate::eval::Sub>,
    flo: u64,
    fhi: u64,
    alo: u64,
}

/// The instance whose block is being walked.
struct InstCx<'b> {
    path: &'b str,
    roots: &'b [super::drivers::Root],
    up: &'b Ups,
    key: &'b [u32],
}

impl InstCx<'_> {
    /// The declared signals the scalars `lo..hi` of root `root` of the
    /// block are, following the ports of blocks and of the instance to the
    /// signals they are associated with; `orig` is the scalar `lo` stands
    /// for in the caller's numbering.
    fn resolve(&self, root: u32, lo: u64, hi: u64, orig: u64, out: &mut Vec<Target>, depth: u32) {
        let Some(r) = self.roots.get(root as usize) else {
            return;
        };
        if depth > 256 || lo >= hi {
            return;
        }
        if !r.up.is_empty() {
            for l in &r.up {
                let (a, b) = (lo.max(l.flo), hi.min(l.fhi));
                if a < b {
                    self.resolve(
                        l.root,
                        l.alo.saturating_add(a - l.flo),
                        l.alo.saturating_add(b - l.flo),
                        orig.saturating_add(a - lo),
                        out,
                        depth + 1,
                    );
                }
            }
            return;
        }
        if r.port
            && let Some(ts) = self.up.get(&r.name)
            && !ts.is_empty()
        {
            for t in ts {
                let (a, b) = (lo.max(t.flo), hi.min(t.fhi));
                if a < b {
                    out.push(Target {
                        path: t.path.clone(),
                        name: t.name.clone(),
                        sub: t.sub.clone(),
                        flo: orig.saturating_add(a - lo),
                        fhi: orig.saturating_add(b - lo),
                        alo: t.alo.saturating_add(a - t.flo),
                    });
                }
            }
            return;
        }
        out.push(Target {
            path: Rc::from(format!("{}{}", self.path, r.rel)),
            name: r.name.clone(),
            sub: r.sub.clone(),
            flo: orig,
            fhi: orig.saturating_add(hi - lo),
            alo: lo,
        });
    }
}

/// A path element: a basic identifier in lower case, an extended one as
/// written (LRM 16.2.5).
pub(super) fn segment(n: &Name) -> String {
    n.to_string()
}

impl<'a> Walk<'a> {
    pub(super) fn new(
        db: &'a dyn Db,
        project: Project,
        req: &'a ElabRequest,
        meter: Rc<Meter>,
    ) -> Self {
        Self {
            db,
            project,
            req,
            lines: Vec::new(),
            facts: Vec::new(),
            metrics: ElabMetrics::default(),
            diagnostics: Vec::new(),
            admitted: 1,
            stopped: false,
            meter,
            refused: false,
            nothing: false,
            limit_reports: 0,
            shared: FastMap::default(),
            withheld: 0,
            first_withheld: None,
            first_withheld_path: String::new(),
            inputs: FastMap::default(),
            lib_aliases: Arc::from(Vec::new()),
            lib_values: Default::default(),
            index: super::external::Index::new(
                !*crate::eval::project_externals_query(db, project)
                    && super::external_packages_query(db, project).is_empty(),
            ),
            root_name: None,
            root_header: None,
            root_open: Arc::default(),
            nodes: None,
        }
    }

    /// Elaborate the hierarchy under the root design entity `entity`.
    pub(super) fn root(&mut self, entity: UnitSource) -> Result<(), String> {
        let named = self.req.architecture.as_ref().map(|a| Name::new(a));
        self.root_with(entity, named, None, String::new())
    }

    /// Elaborate the hierarchy the configuration declaration `unit` defines
    /// (LRM 3.4.1, 14.2): its entity, with the architecture and under the
    /// block configuration it names.
    pub(super) fn configuration_root(&mut self, unit: UnitSource) -> Result<(), String> {
        let name = unit_id_of(self.db, unit)
            .map(|i| i.primary)
            .ok_or("the root is not a library unit")?;
        // A configuration rejected before elaboration elaborates nothing;
        // the diagnostics of the earlier stages say why.
        if *super::config::configuration_rejected_query(self.db, self.project, unit) {
            self.lines.push(Line {
                depth: 0,
                text: format!("{}: not elaborated", segment(&name)),
            });
            return Ok(());
        }
        let c = super::config::configured(self.db, self.project, unit).ok_or_else(|| {
            format!(
                "configuration {} names no entity of its library",
                segment(&name)
            )
        })?;
        let named = match (&self.req.architecture, &c.arch) {
            (Some(a), Some(b)) if Name::new(a) != *b => {
                return Err(format!(
                    "configuration {} configures architecture {}, not {a}",
                    segment(&name),
                    segment(b)
                ));
            }
            (Some(a), None) => Some(Name::new(a)),
            (_, b) => b.clone(),
        };
        let note = format!(" [configuration {}]", segment(&name));
        self.root_with(c.entity, named, c.conf, note)
    }

    fn root_with(
        &mut self,
        entity: UnitSource,
        named: Option<Name>,
        config: Option<super::config::Conf>,
        note: String,
    ) -> Result<(), String> {
        let id = unit_id_of(self.db, entity).ok_or("the root is not a library unit")?;
        let arch = block::architecture_of(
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
        let mut cxs = Contexts::metered(self.meter.clone());
        let mut issues = Vec::new();
        // The external names of the root's generic and port clauses, bound
        // as the walk bound them (LRM 8.7).
        let path = super::root_path(&id.primary);
        let mut env = Env::default();
        if let Some(i) = self.inputs.get(path.as_str()) {
            let map: crate::eval::ExtMap = i
                .binds
                .iter()
                .filter(|(r, ..)| r.is_empty())
                .map(|(_, k, b)| (k.clone(), b.clone()))
                .collect();
            env.ext = Some(Rc::new(map));
        }
        // A default of the root may read a library package (LRM 14.2).
        if !self.lib_values.is_empty() {
            env.lib = Some(self.lib_values.map.clone());
        }
        let mut ev = Ev::elaborating(
            self.db,
            self.project,
            Arena::Unit(entity),
            Rc::new(env),
            &mut cxs,
        );
        let h = header::elaborate(
            self.db,
            self.project,
            &mut ev,
            entity,
            ItemTree::ROOT,
            Actuals::Host(&self.req.generics),
            &mut issues,
        );
        // What a used up budget stopped is no fault of a value of the host.
        if self.meter.over() {
            self.nothing = true;
            return Ok(());
        }
        let h = h?;
        let header = Header {
            entity,
            arch,
            types: None,
            generics: Arc::from(h.generics),
            ports: Arc::from(h.ports),
            config,
            place: None,
            ext: None,
            nested: false,
            met: Arc::from(ev.take_externals()),
        };
        self.root_name = Some(id.primary.clone());
        self.root_open = h.open.into();
        self.issues(&path, &issues);
        self.visit(Visit {
            header,
            path,
            kid: None,
            at: None,
            depth: 0,
            level: 0,
            label: segment(&id.primary),
            unit: format!(
                "{}.{}({arch_name})",
                segment(&id.library),
                segment(&id.primary)
            ),
            note,
            faulty: false,
            up: Rc::default(),
            key: Vec::new(),
            externals: Vec::new(),
        });
        Ok(())
    }

    fn pending(&mut self, path: &str, kind: &'static str) {
        self.facts.push(format!("pending {path} {kind}"));
        *self.metrics.pending.entry(kind).or_default() += 1;
    }

    fn issues<'i>(&mut self, path: &str, issues: impl IntoIterator<Item = &'i ElabIssue>) {
        for i in issues {
            if i.severity == Severity::Error {
                self.metrics.diagnostics += 1;
            }
            self.diagnostics.push(i.diagnostic(self.db, path));
        }
    }

    fn limit(
        &mut self,
        arena: Arena,
        at: crate::eval::Loc,
        code: &'static str,
        message: String,
        path: &str,
    ) {
        let issue = ElabIssue {
            arena,
            at,
            code,
            severity: Severity::Error,
            message,
            related: None,
            more: Vec::new(),
        };
        // A recursion can put very many instances beyond the depth limit,
        // each its own error; past a fixed number they are counted, and
        // one closing report says how many.
        if self.limit_reports >= LIMIT_REPORTS {
            self.withheld += 1;
            if self.first_withheld.is_none() {
                self.first_withheld = Some(issue);
                self.first_withheld_path = path.to_owned();
            }
            return;
        }
        self.limit_reports += 1;
        self.issues(path, &[issue]);
    }

    /// Admit one more block under the limit; once the limit is reached the
    /// first block refused is diagnosed at `at`, and none after it is
    /// admitted.
    fn admit(&mut self, arena: Arena, at: crate::eval::Loc, what: &str, path: &str) -> bool {
        if self.stopped {
            return false;
        }
        if self.admitted >= self.req.max_instances {
            self.limit(
                arena,
                at,
                code::INSTANCES,
                format!(
                    "this {what} is beyond the limit of {} instances",
                    self.req.max_instances
                ),
                path,
            );
            self.stopped = true;
            return false;
        }
        self.admitted += 1;
        true
    }

    /// Visit an instance and every instance under it, depth first in
    /// source order, with an explicit stack. The limit on instances counts
    /// every instance and block admitted; once it is reached, no further
    /// one is elaborated, and the first one refused is diagnosed.
    fn visit(&mut self, root: Visit) {
        let mut stack = vec![Work::Visit(Box::new(root))];
        while let Some(w) = stack.pop() {
            let v = match w {
                Work::Visit(v) => *v,
                Work::Line(depth, text) => {
                    self.lines.push(Line { depth, text });
                    continue;
                }
            };
            if self.refused {
                self.refuse(&v);
                continue;
            }
            self.shared.clear();
            let mut header = v.header.clone();
            if let Some(i) = self.inputs.get(v.path.as_str()) {
                // A value an instance visited before this one settled in
                // this walk reaches this one in this walk.
                let i = match self.index.refresh(i) {
                    Some(fresh) => {
                        self.inputs
                            .insert(Arc::from(v.path.as_str()), fresh.clone());
                        fresh
                    }
                    None => i.clone(),
                };
                header.ext = Some(i);
            }
            // The aliases library packages declare, which any unit may name.
            if !self.lib_aliases.is_empty() || !self.lib_values.is_empty() {
                let mut e = header.ext.as_deref().cloned().unwrap_or_default();
                e.aliases = self.lib_aliases.clone();
                e.lib = self.lib_values.clone();
                header.ext = Some(Arc::new(e));
            }
            let shown = (v.level == 0 || self.nodes.is_some()).then(|| header.clone());
            let b: Arc<Block> = elab_block_query(
                self.db,
                self.project,
                header,
                self.req.arch_default,
                self.req.max_instances,
            );
            // An instance takes the work of its block also where another one
            // with an equal header was elaborated before, in this request or
            // an earlier one.
            self.meter.spend(b.work);
            if self.meter.over() {
                self.refuse(&v);
                continue;
            }
            self.metrics.instances += 1;
            self.metrics.work = self.meter.spent();
            if v.level == 0 {
                self.root_header = shown.clone();
            }
            if let (Some(nodes), Some(header)) = (&mut self.nodes, shown) {
                let id = nodes.len() as u32;
                nodes.push(Node {
                    header,
                    cut: Cut::default(),
                    kids: Vec::new(),
                });
                if let Some((above, i)) = v.kid {
                    nodes[above as usize].kids[i as usize] = Some(id);
                }
            }
            self.instance(&v, &b);
            let root = if v.key.is_empty() {
                self.root_name.clone()
            } else {
                None
            };
            self.index.instance(
                &v.path,
                v.key.clone(),
                b.clone(),
                root,
                vec![v.header.entity, v.header.arch],
            );
            // An instance whose generic has no value, after an error
            // reported for it, elaborates nothing beneath it: whatever
            // depends on that value would only repeat the error.
            let failed = v
                .header
                .generics
                .iter()
                .any(|(_, g)| matches!(g, Generic::Value(Err(Stop::Failed))));
            if failed && (!b.region.children.is_empty() || !b.region.processes.is_empty()) {
                self.index.gone(&v.path);
                self.lines.push(Line {
                    depth: v.depth + 1,
                    text: "statements: not elaborated, a generic has no value".to_owned(),
                });
                continue;
            }
            // Likewise an instance whose association has an error: its
            // block is elaborated from the formals alone, and what lies
            // beneath it would only repeat that error or, in a recursive
            // design, never end.
            if v.faulty && (!b.region.children.is_empty() || !b.region.processes.is_empty()) {
                self.index.gone(&v.path);
                self.lines.push(Line {
                    depth: v.depth + 1,
                    text: "statements: not elaborated, its association has an error".to_owned(),
                });
                continue;
            }
            let carena = Arena::Body(BodyId::Concurrent(v.header.arch));
            let mut next = Vec::new();
            let admitted = self.admitted;
            let open = !self.stopped;
            let inst = InstCx {
                path: &v.path,
                roots: &b.roots,
                up: &v.up,
                key: &v.key,
            };
            self.children(
                &b.region,
                &v.path,
                v.depth + 1,
                v.level + 1,
                carena,
                &inst,
                &mut next,
            );
            if let Some(n) = self.nodes.as_mut().and_then(|n| n.last_mut()) {
                n.cut = Cut {
                    deep: v.level + 1 > self.req.max_depth,
                    admitted: self.stopped.then_some(if open {
                        (self.admitted - admitted) as u32
                    } else {
                        0
                    }),
                    worked: None,
                };
            }
            stack.extend(next.into_iter().rev());
        }
    }

    /// Leave out an instance that was admitted, as the limit on work is
    /// passed: the first one is reported.
    fn refuse(&mut self, v: &Visit) {
        let first = !std::mem::replace(&mut self.refused, true);
        let Some((arena, at)) = v.at else {
            self.nothing = true;
            return;
        };
        self.index.gone(&v.path);
        self.lines.push(Line {
            depth: v.depth,
            text: format!("{}: not elaborated", v.label),
        });
        if let (Some((above, i)), Some(nodes)) = (v.kid, &mut self.nodes) {
            nodes[above as usize].cut.worked.get_or_insert(i);
        }
        if first {
            let issue = ElabIssue {
                arena,
                at,
                code: code::WORK,
                severity: Severity::Error,
                message: format!(
                    "neither this instance nor any after it is elaborated: {}",
                    super::beyond_work(self.db, self.project)
                ),
                related: None,
                more: Vec::new(),
            };
            self.issues(&v.path, &[issue]);
        }
    }

    /// Note an instance of the node being walked, which is visited or
    /// refused: its place there.
    fn kid(&mut self) -> Option<(u32, u32)> {
        let nodes = self.nodes.as_mut()?;
        let above = nodes.len() as u32 - 1;
        let kids = &mut nodes.last_mut()?.kids;
        kids.push(None);
        Some((above, kids.len() as u32 - 1))
    }

    /// The items of a block: its generics, ports, signals and constants.
    fn items(&mut self, r: &Region, path: &str, depth: usize, out: &mut Vec<Work>) {
        for it in &r.items {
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
                ItemKind::Signal | ItemKind::Guard => {
                    self.metrics.signals += 1;
                    "signal"
                }
                ItemKind::Constant => "constant",
                ItemKind::Variable => "variable",
            };
            out.push(Work::Line(depth, format!("{word} {name} {}", it.text)));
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
                ItemKind::Guard | ItemKind::Constant | ItemKind::Variable => {}
            }
            if let Some(bounds) = &it.bounds {
                self.facts.push(format!("bounds {path} {name} {bounds}"));
            }
        }
    }

    /// The external names of a block, each with the path of its object
    /// (LRM 8.7).
    fn externals(&mut self, r: &Region, path: &str, depth: usize, out: &mut Vec<Work>) {
        self.external_lines(&r.externals, path, depth, out);
    }

    fn external_lines(
        &mut self,
        lines: &[super::external::ExtLine],
        path: &str,
        depth: usize,
        out: &mut Vec<Work>,
    ) {
        for x in lines {
            self.metrics.externals += 1;
            if x.target.is_some() {
                self.metrics.bound_externals += 1;
            }
            let target = x.target.as_deref().unwrap_or("?");
            out.push(Work::Line(
                depth,
                format!("external {} {} : {} -> {target}", x.class, x.path, x.view),
            ));
            self.facts
                .push(format!("external {path} {} {} {target}", x.class, x.path));
        }
    }

    /// The children of the block at `path`, whose lines are at `depth`, in
    /// an instance at depth `level` below the root: their lines and
    /// facts, and the instances to visit, in order, appended to `out`.
    #[allow(clippy::too_many_arguments)]
    fn children(
        &mut self,
        r: &Region,
        path: &str,
        depth: usize,
        level: usize,
        carena: Arena,
        inst: &InstCx<'_>,
        out: &mut Vec<Work>,
    ) {
        for c in &r.children {
            let label = segment(&c.label);
            let cpath = format!("{path}:{label}");
            self.issues(&cpath, &c.issues);
            match &c.kind {
                ChildKind::Instance {
                    header,
                    library,
                    entity,
                    arch,
                    component,
                    configuration,
                } => {
                    let kid = self.kid();
                    if level > self.req.max_depth {
                        self.limit(
                            carena,
                            c.at,
                            code::DEPTH,
                            format!(
                                "this instance is at depth {level}, deeper than the limit of {}",
                                self.req.max_depth
                            ),
                            &cpath,
                        );
                        self.index.kid(path, &c.label, super::external::Kid::Gone);
                        out.push(Work::Line(depth, format!("{label}: not elaborated")));
                        continue;
                    }
                    if !self.admit(carena, c.at, "instance", &cpath) {
                        self.index.kid(path, &c.label, super::external::Kid::Gone);
                        out.push(Work::Line(depth, format!("{label}: not elaborated")));
                        continue;
                    }
                    self.index.kid(
                        path,
                        &c.label,
                        super::external::Kid::Region(Arc::from(cpath.as_str())),
                    );
                    // The place of the instance in the order of elaboration, for
                    // binding external names.
                    let key = if self.index.off {
                        Vec::new()
                    } else {
                        let mut key = inst.key.to_vec();
                        key.push(c.tick);
                        key
                    };
                    let unit = format!(
                        "{}.{}({})",
                        segment(library),
                        segment(entity),
                        segment(arch)
                    );
                    let mut note = component.as_ref().map_or_else(String::new, |c| {
                        format!(" [component {}]", segment(&c.key.name))
                    });
                    if let Some(c) = configuration.and_then(|c| unit_id_of(self.db, c)) {
                        note.push_str(&format!(" [configuration {}]", segment(&c.primary)));
                    }
                    out.push(Work::Visit(Box::new(Visit {
                        header: header.clone(),
                        path: cpath,
                        kid,
                        at: Some((carena, c.at)),
                        depth,
                        level,
                        label,
                        unit,
                        note,
                        faulty: c.issues.iter().any(|i| i.severity == Severity::Error),
                        up: Rc::new(child_up(inst, header, &c.up)),
                        key,
                        externals: c.externals.clone(),
                    })));
                }
                ChildKind::Unbound { component } => {
                    // An unbound instance has no block (LRM 14.5.4).
                    self.metrics.unbound += 1;
                    self.index
                        .kid(path, &c.label, super::external::Kid::Unbound);
                    self.facts.push(format!("instance {cpath} unbound"));
                    out.push(Work::Line(
                        depth,
                        format!(
                            "{label}: unbound [component {}]",
                            segment(&component.key.name)
                        ),
                    ));
                }
                ChildKind::Block(inner) => {
                    if !self.admit(carena, c.at, "block", &cpath) {
                        self.index.kid(path, &c.label, super::external::Kid::Gone);
                        out.push(Work::Line(depth, format!("{label}: not elaborated")));
                        continue;
                    }
                    self.index.kid(
                        path,
                        &c.label,
                        super::external::Kid::Region(Arc::from(cpath.as_str())),
                    );
                    self.index.region(&cpath);
                    out.push(Work::Line(depth, format!("{label}: block")));
                    self.issues(&cpath, &inner.issues);
                    self.block(inner, &cpath, depth + 1, level, carena, inst, out);
                }
                ChildKind::Generate {
                    what,
                    blocks,
                    param,
                } => {
                    let mut fors = FastMap::default();
                    let mut alt = None;
                    if blocks.is_empty() {
                        out.push(Work::Line(
                            depth,
                            format!("{label}: {what} generate, no block"),
                        ));
                    }
                    let key = (carena, c.at);
                    let mut seen = self.shared.remove(&key).unwrap_or_default();
                    for g in blocks {
                        let gpath = match &g.index {
                            Some(i) => format!("{cpath}({i})"),
                            None => cpath.clone(),
                        };
                        let shown = match &g.index {
                            Some(i) => format!("{label}({i})"),
                            None => label.clone(),
                        };
                        if !self.index.off {
                            match g.value {
                                Some(v) => {
                                    fors.insert(v, Arc::<str>::from(gpath.as_str()));
                                }
                                None => alt = Some(Arc::<str>::from(gpath.as_str())),
                            }
                        }
                        self.index.region(&gpath);
                        if !self.admit(carena, c.at, "generated block", &gpath) {
                            out.push(Work::Line(depth, format!("{shown}: not elaborated")));
                            break;
                        }
                        let alternative = match &g.alternative {
                            Some((Some(l), _)) => {
                                self.facts
                                    .push(format!("alternative {gpath} {}", segment(l)));
                                format!(", alternative {}", segment(l))
                            }
                            Some((None, n)) => format!(", alternative {n}"),
                            None => String::new(),
                        };
                        out.push(Work::Line(
                            depth,
                            format!("{shown}: {what} generate{alternative}"),
                        ));
                        // A fault the blocks of one generate statement share,
                        // as one that does not depend on the parameter, is
                        // reported for the first block only, also where the
                        // statement is itself inside a generated block.
                        let fresh: Vec<&ElabIssue> = g
                            .region
                            .issues
                            .iter()
                            .filter(|i| seen.insert((*i).clone()))
                            .collect();
                        self.issues(&gpath, fresh);
                        self.block(&g.region, &gpath, depth + 1, level, carena, inst, out);
                    }
                    self.shared.insert(key, seen);
                    if !self.index.off {
                        let kid = if param.is_some() {
                            super::external::Kid::For {
                                param: param.clone(),
                                blocks: fors,
                            }
                        } else {
                            super::external::Kid::Alt(alt)
                        };
                        self.index.kid(path, &c.label, kid);
                    }
                }
                ChildKind::Pending(kind, _) => {
                    self.index.kid(path, &c.label, super::external::Kid::Gone);
                    self.pending(&cpath, kind);
                    out.push(Work::Line(depth, format!("{label}: pending {kind}")));
                }
                ChildKind::Stopped(why) => {
                    self.index.kid(path, &c.label, super::external::Kid::Gone);
                    out.push(Work::Line(depth, format!("{label}: not elaborated, {why}")));
                }
                ChildKind::Failed => {
                    self.index.kid(path, &c.label, super::external::Kid::Gone);
                    out.push(Work::Line(depth, format!("{label}: not elaborated")));
                }
            }
        }
        self.processes(r, path, depth, inst, out);
    }

    /// The processes of a block, after its children: each with its
    /// sensitivity set, the constants and variables of its declarative
    /// part and the signals it drives; the facts of each and of its drivers
    /// on the declared signals its ports lead to.
    fn processes(
        &mut self,
        r: &Region,
        path: &str,
        depth: usize,
        inst: &InstCx<'_>,
        out: &mut Vec<Work>,
    ) {
        if r.processes.is_empty() {
            return;
        }
        let show = super::show::Show::new(self.db, self.project);
        for p in &r.processes {
            self.metrics.processes += 1;
            let label = segment(&p.label);
            let ppath = format!("{path}:{label}");
            self.facts.push(format!("process {ppath}"));
            let postponed = if p.postponed { "postponed " } else { "" };
            out.push(Work::Line(depth, format!("{label}: {postponed}{}", p.word)));
            if let Some((all, names)) = &p.sensitivity {
                let names = names.join(", ");
                out.push(Work::Line(
                    depth + 1,
                    if *all {
                        format!("sensitivity all: {names}")
                    } else {
                        format!("sensitivity {names}")
                    },
                ));
            }
            for it in &p.items {
                let word = match it.kind {
                    ItemKind::Variable => "variable",
                    _ => "constant",
                };
                out.push(Work::Line(
                    depth + 1,
                    format!("{word} {} {}", segment(&it.name), it.text),
                ));
            }
            for d in &p.drives {
                self.metrics.drivers += 1;
                let Some(root) = inst.roots.get(d.root as usize) else {
                    continue;
                };
                let name = segment(&root.name);
                let parts = match &root.sub {
                    Some(s) => super::drivers::parts(&show, s, d.lo, d.hi),
                    None => vec![String::new()],
                };
                for part in parts {
                    out.push(Work::Line(depth + 1, format!("drives {name}{part}")));
                }
                let mut targets = Vec::new();
                inst.resolve(d.root, d.lo, d.hi, 0, &mut targets, 0);
                for t in targets {
                    let parts = match &t.sub {
                        Some(s) => super::drivers::parts(
                            &show,
                            s,
                            t.alo,
                            t.alo.saturating_add(t.fhi - t.flo),
                        ),
                        None => vec![String::new()],
                    };
                    for part in parts {
                        let part = if part.is_empty() {
                            String::new()
                        } else {
                            format!(" {part}")
                        };
                        self.facts.push(format!(
                            "driver {} {} {ppath}{part}",
                            t.path,
                            segment(&t.name)
                        ));
                    }
                }
            }
            for (t, part) in &p.remote {
                self.metrics.drivers += 1;
                out.push(Work::Line(depth + 1, format!("drives {t}{part}")));
                if let Some((region, name)) = t.rsplit_once(':') {
                    let part = if part.is_empty() {
                        String::new()
                    } else {
                        format!(" {part}")
                    };
                    self.facts
                        .push(format!("driver {region} {name} {ppath}{part}"));
                }
            }
        }
    }

    /// A block statement or a block a generate statement represents; the
    /// caller reports the block's own issues.
    #[allow(clippy::too_many_arguments)]
    fn block(
        &mut self,
        r: &Region,
        path: &str,
        depth: usize,
        level: usize,
        carena: Arena,
        inst: &InstCx<'_>,
        out: &mut Vec<Work>,
    ) {
        self.metrics.blocks += 1;
        self.facts.push(format!("scope {path}"));
        self.items(r, path, depth, out);
        self.externals(r, path, depth, out);
        self.children(r, path, depth, level, carena, inst, out);
    }

    fn instance(&mut self, v: &Visit, b: &Block) {
        let path = &v.path;
        let text = format!("{}: {}{}", v.label, v.unit, v.note);
        self.lines.push(Line {
            depth: v.depth,
            text,
        });
        let id = unit_id_of(self.db, v.header.entity);
        let arch = unit_id_of(self.db, v.header.arch).and_then(|i| i.secondary);
        // `ENTITY(ARCH)`, without the library (decision 0030).
        if let (Some(id), Some(arch)) = (id, arch) {
            self.facts.push(format!(
                "instance {path} {}({})",
                segment(&id.primary),
                segment(&arch)
            ));
        }
        self.facts.push(format!("scope {path}"));
        self.issues(path, &b.region.issues);
        self.metrics.unknown_generics += b.unknown_generics;
        let mut out = Vec::new();
        self.items(&b.region, path, v.depth + 1, &mut out);
        self.external_lines(&v.externals, path, v.depth + 1, &mut out);
        self.externals(&b.region, path, v.depth + 1, &mut out);
        for w in out {
            if let Work::Line(depth, text) = w {
                self.lines.push(Line { depth, text });
            }
        }
    }

    /// Report the faults of binding external names, each with the path
    /// of the instance of the name.
    pub(super) fn external_issues(&mut self, issues: Vec<(String, ElabIssue)>) {
        for (path, i) in issues {
            self.issues(&path, &[i]);
        }
    }

    pub(super) fn finish(mut self) -> ElabReport {
        if let Some(first) = self.first_withheld.take() {
            let path = std::mem::take(&mut self.first_withheld_path);
            let closing = ElabIssue {
                code: code::WITHHELD,
                message: format!(
                    "{} more instances or blocks beyond a limit are not reported one by one, after the first {LIMIT_REPORTS} such reports; this is the first of them",
                    self.withheld
                ),
                ..first
            };
            self.issues(&path, &[closing]);
        }
        self.facts.sort();
        self.facts.dedup();
        ElabReport {
            eval: Default::default(),
            diagnostics: self.diagnostics,
            lines: self.lines,
            facts: self.facts,
            metrics: self.metrics,
            root: self.root_header.map(|header| super::RootUnit {
                header,
                open: self.root_open,
                configuration: None,
                nodes: self.nodes.unwrap_or_default(),
            }),
        }
    }
}

/// The declared signals each port of a design entity instance is
/// associated with as a whole, from the links of its instance statement.
fn child_up(
    inst: &InstCx<'_>,
    header: &Header,
    links: &[(Name, Vec<super::drivers::Link>)],
) -> Ups {
    let mut up = Ups::default();
    let sizes: FastMap<&Name, Option<u64>> = header
        .ports
        .iter()
        .map(|(k, s)| (&k.name, s.as_ref().ok().and_then(crate::eval::scalars)))
        .collect();
    for (port, ls) in links {
        let Some(size) = sizes.get(port).copied().flatten() else {
            continue;
        };
        let mut targets = Vec::new();
        for l in ls {
            let hi = l.fhi.min(size);
            if l.flo < hi {
                inst.resolve(
                    l.root,
                    l.alo,
                    l.alo.saturating_add(hi - l.flo),
                    l.flo,
                    &mut targets,
                    0,
                );
            }
        }
        up.insert(port.clone(), targets);
    }
    up
}
