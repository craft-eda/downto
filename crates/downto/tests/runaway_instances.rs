//! Packages that hold an instance of themselves in their declarations: right
//! away, through one another, in nested packages, through aliases and through
//! generic packages (LRM 1076-2008 4.9, 6.5.5, 6.6.1, 13.5; DT0218, DT0211).
//! A name through such an instance can go forward in the text and never end.
//! Every one of these sources is an error, so it has to end with its errors,
//! the same ones in a new session and in one that held another source. A
//! source that does not end takes the memory of its process along, so each
//! runs in a child process with a limit on time and on memory.
use downto::SourceId;
use downto::api::{ElabRequest, Session};
use std::fmt::Write as _;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

mod common;
use common::mutate::Rng;
use common::pool;

/// How long one source may take, and the memory of its process in KiB. The
/// slowest takes a small part of a second.
const LIMIT: Duration = Duration::from_secs(60);
const MEMORY: u64 = 2 << 20;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// A generic package.
    Package,
    Instance,
    /// An interface package of the package that declares it.
    Generic,
    Alias,
}

struct Item {
    kind: Kind,
    /// The package that declares it; none for the outermost declarations.
    parent: Option<usize>,
    /// What a package declares, in order.
    items: Vec<usize>,
    /// What the name in the declaration of the others denotes.
    names: Option<usize>,
    /// The name it is written with, where that is not left to chance.
    written: Option<String>,
}

/// The declarations of a source: item `n` is named `n` with a letter before.
struct Maker {
    rng: Rng,
    items: Vec<Item>,
}

impl Maker {
    fn item(&mut self, kind: Kind, parent: Option<usize>) -> usize {
        let n = self.items.len();
        self.items.push(Item { kind, parent, items: Vec::new(), names: None, written: None });
        if let Some(p) = parent {
            self.items[p].items.push(n);
        }
        n
    }

    /// The declarations of a package, those of the packages in it included,
    /// before any of them names anything.
    fn package(&mut self, parent: Option<usize>, depth: usize) -> usize {
        let p = self.item(Kind::Package, parent);
        if self.rng.below(3) == 0 {
            self.item(Kind::Generic, Some(p));
        }
        for _ in 0..2 + self.rng.below(4) {
            match self.rng.below(5) {
                0 | 1 if depth > 0 => {
                    self.package(Some(p), depth - 1);
                }
                2 => {
                    self.item(Kind::Alias, Some(p));
                }
                _ => {
                    self.item(Kind::Instance, Some(p));
                }
            }
        }
        p
    }

    /// Let the item `n` name `to`, the declaration that `path` ends in.
    fn write(&mut self, n: usize, path: &[usize], to: usize) {
        let path: Vec<String> = path.iter().map(|i| self.name(*i)).collect();
        self.items[n].written = Some(path.join("."));
        self.items[n].names = Some(to);
    }

    /// In `p`, which holds the instance `own` of itself, a package with an
    /// interface package that is named through `own` and through an instance
    /// that `p` declares later, so that it leads to itself. Gives that
    /// instance and the package.
    fn ahead(&mut self, p: usize, own: usize) -> (usize, usize) {
        let around = self.item(Kind::Package, Some(p));
        let through = self.item(Kind::Instance, Some(around));
        let last = self.package(Some(around), 0);
        let formal = self.item(Kind::Generic, Some(last));
        if self.rng.below(2) == 0 {
            self.package(Some(p), 1);
        }
        let later = self.item(Kind::Instance, Some(p));
        self.write(later, &[around], around);
        self.write(through, &[own, later], later);
        self.write(formal, &[through, last], last);
        (later, last)
    }

    /// The package whose declarations a name selects from the item `n`.
    fn holds(&self, mut n: usize) -> Option<usize> {
        // As many steps as there are items leave every cycle of names.
        for _ in 0..self.items.len() {
            if self.items[n].kind == Kind::Package {
                return Some(n);
            }
            n = self.items[n].names?;
        }
        None
    }

    fn name(&self, n: usize) -> String {
        let letter = match self.items[n].kind {
            Kind::Package => 'g',
            Kind::Instance => 'i',
            Kind::Generic => 'q',
            Kind::Alias => 'a',
        };
        format!("{letter}{n}")
    }

    /// A name for a declaration visible at the item `at`, or for one that is
    /// reached from there through instances, of a package if `package`.
    fn path(&mut self, at: usize, package: bool) -> (String, usize) {
        if let (Some(w), Some(n)) = (&self.items[at].written, self.items[at].names)
            && package
        {
            return (w.clone(), n);
        }
        let mut seen = Vec::new();
        let mut outer = self.items[at].parent;
        while let Some(p) = outer {
            seen.push(p);
            seen.extend(self.items[p].items.iter().filter(|i| **i < at));
            outer = self.items[p].parent;
        }
        let outermost = |i: &Item| i.parent.is_none() && i.kind != Kind::Generic;
        seen.extend((0..at).filter(|i| outermost(&self.items[*i])));
        let mut best = None;
        for _ in 0..20 {
            let mut n = seen[self.rng.below(seen.len())];
            let mut text = self.name(n);
            for _ in 0..self.rng.below(5) {
                let through = self.items[n].kind != Kind::Package;
                let Some(p) = self.holds(n).filter(|_| through) else {
                    break;
                };
                let list = &self.items[p].items;
                if list.is_empty() {
                    break;
                }
                n = list[self.rng.below(list.len())];
                let _ = write!(text, ".{}", self.name(n));
            }
            let found = (text, n);
            // Now and then a name of another kind, which is one more error.
            if !package || self.items[n].kind == Kind::Package || self.rng.below(24) == 0 {
                return found;
            }
            best = Some(found);
        }
        best.expect("a name")
    }

    /// The text of the item `n`, with what it names.
    fn text(&mut self, n: usize) -> String {
        let name = self.name(n);
        match self.items[n].kind {
            Kind::Package => {
                let list = self.items[n].items.clone();
                let (generics, rest): (Vec<_>, Vec<_>) =
                    list.into_iter().partition(|i| self.items[*i].kind == Kind::Generic);
                let mut out = format!("package {name} is\ngeneric (k{n} : integer := 1");
                for i in generics {
                    let _ = write!(out, ";\n{}", self.text(i));
                }
                let _ = writeln!(out, ");\nconstant c{n} : integer := k{n} + 1;");
                for i in rest {
                    out += &self.text(i);
                }
                out + "end package;\n"
            }
            Kind::Generic => {
                let (path, to) = self.path(n, true);
                self.items[n].names = Some(to);
                let map = ["<>", "<>", "default"][self.rng.below(3)];
                format!("package {name} is new {path} generic map ({map})")
            }
            Kind::Alias => {
                let (path, to) = self.path(n, false);
                self.items[n].names = Some(to);
                format!("alias {name} is {path};\n")
            }
            Kind::Instance => {
                let (path, to) = self.path(n, true);
                self.items[n].names = Some(to);
                let mut map = String::new();
                if let Some(p) = self.holds(to) {
                    let list = self.items[p].items.iter();
                    let generic = list.copied().find(|i| self.items[*i].kind == Kind::Generic);
                    if let Some(q) = generic {
                        let actual = self.path(n, false).0;
                        map = format!(" generic map ({} => {actual})", self.name(q));
                    } else if self.rng.below(2) == 0 {
                        map = format!(" generic map (k{p} => 2)");
                    }
                }
                format!("package {name} is new {path}{map};\n")
            }
        }
    }
}

/// A source with a package that is instantiated inside itself, right away, by
/// way of an alias or by way of a second library package.
fn source(seed: u64) -> String {
    let mut m = Maker { rng: Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1), items: Vec::new() };
    let form = m.rng.below(6);
    let count = 1 + m.rng.below(2);
    let mut out = String::new();
    let mut ahead = None;
    for _ in 0..count {
        // Its first declaration is the instance of itself. What the others
        // name can go through it.
        let p = m.item(Kind::Package, None);
        let to = match form {
            0 => {
                let a = m.item(Kind::Alias, Some(p));
                m.items[a].names = Some(p);
                a
            }
            _ => p,
        };
        let i = m.item(Kind::Instance, Some(p));
        m.items[i].names = Some(to);
        if form == 2 && ahead.is_none() {
            let (later, last) = m.ahead(p, i);
            ahead = Some((p, later, last));
        }
        for _ in 0..1 + m.rng.below(3) {
            match m.rng.below(3) {
                0 => {
                    m.item(Kind::Instance, Some(p));
                }
                _ => {
                    m.package(Some(p), 2);
                }
            }
        }
        let own = [m.name(p), m.name(to), m.name(i)];
        let library = form == 1;
        let within = if library { "work." } else { "" };
        let _ = writeln!(out, "package {} is\ngeneric (k{p} : integer := 1);", own[0]);
        if to != p {
            let _ = writeln!(out, "alias {} is {};", own[1], own[0]);
        }
        let _ = writeln!(out, "package {} is new {within}{};", own[2], own[1]);
        for n in m.items[p].items.clone() {
            if n > i {
                out += &m.text(n);
            }
        }
        out += "end package;\n";
        if library {
            break;
        }
    }
    let library = form == 1;
    let mut last = String::new();
    let mut header = String::new();
    let mut map = String::new();
    let mut given = None;
    if let Some((p, later, inner)) = ahead {
        let holder = m.item(Kind::Instance, None);
        m.write(holder, &[p], p);
        let actual = m.item(Kind::Instance, None);
        m.write(actual, &[holder, later, inner], inner);
        last += &(m.text(holder) + &m.text(actual));
        given = Some((actual, vec![holder, later, inner]));
    }
    for _ in 0..3 {
        let i = m.item(Kind::Instance, None);
        last += &m.text(i);
    }
    for _ in 0..2 {
        let q = m.item(Kind::Generic, None);
        let given = given.take();
        if let Some((_, path)) = &given {
            m.write(q, path, path[2]);
        }
        let text = m.text(q);
        let _ = write!(header, "{}{text}", if header.is_empty() { "" } else { ";\n" });
        let actual = match given {
            Some((actual, _)) => m.name(actual),
            None => m.path(q, false).0,
        };
        let _ = write!(map, "{}{actual}", if map.is_empty() { "" } else { ", " });
    }
    let held = if library {
        // Library units, each name of which goes through the library.
        let last = last.replace("is new ", "is new work.").replace("=> i", "=> work.i");
        format!("{out}{last}")
    } else {
        format!("package p is\n{out}{last}end package;\n")
    };
    let clause = if library { "use work.all;" } else { "use work.p.all;" };
    format!(
        "{held}{clause}\nentity sub is\ngeneric ({header});\nend entity;\narchitecture a of sub is\nbegin\nend architecture;\n\
         {clause}\nentity top is\nend entity;\narchitecture x of top is\nbegin\ns : entity work.sub generic map ({map});\nend architecture;\n"
    )
}

/// The diagnostics of the hierarchy, or of the design, of what `s` holds.
fn found(s: &Session, design: bool) -> Vec<String> {
    let root = ElabRequest::new("work", "top");
    let all = match design {
        true => s.design(&root).map(|r| r.diagnostics),
        false => s.elab(&root).map(|r| r.diagnostics),
    };
    let all = all.expect("a root");
    let mut all: Vec<String> = all.iter().map(|(_, d)| format!("{d:?}")).collect();
    all.sort();
    all
}

fn session(text: &str) -> Session {
    let mut s = Session::default();
    s.set_file(SourceId(0), "t.vhd", "work", text);
    s
}

/// What is wrong with the diagnostics of the source of `seed`.
fn fault(seed: u64) -> Option<String> {
    let text = source(seed);
    let new = session(&text);
    let elab = found(&new, false);
    let design = found(&new, true);
    if !elab.iter().any(|d| d.contains("DT0218") || d.contains("DT0211")) {
        return Some(format!("no error of the instance: {elab:?}"));
    }
    if found(&session(&text), true) != design {
        return Some("another order of the requests gives other diagnostics".to_owned());
    }
    // The session held a source with another structure, then one that differs
    // in a value, and answered for both.
    let mut s = session(&source(seed + 1));
    found(&s, true);
    s.set_file(SourceId(0), "t.vhd", "work", text.replace(":= 1", ":= 7"));
    found(&s, true);
    s.set_file(SourceId(0), "t.vhd", "work", text.as_str());
    if found(&s, true) != design || found(&s, false) != elab {
        return Some("an edited session gives other diagnostics".to_owned());
    }
    None
}

/// The sources of the test below from `RUNAWAY_SEED`, in a child process.
#[test]
fn part_of_the_runaway_instances() {
    let number = |name| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok());
    let Some(seed) = number("RUNAWAY_SEED") else {
        return;
    };
    let run = move || println!("\nresult {}", fault(seed).unwrap_or_else(|| "none".to_owned()));
    let thread = std::thread::Builder::new().stack_size(4 << 20).spawn(run);
    thread.expect("a thread").join().expect("no panic");
}

/// A package with `n` declarations that each name the next one through an
/// instance of the package in itself, and the last the first: interface
/// packages, or the actuals of generic maps if `maps`.
fn ring(maps: bool, n: usize) -> String {
    let (before, formal, actual) = match maps {
        false => ("package g is\ngeneric (k : integer := 1);\npackage i is new g;\n", "m0", ""),
        true => (
            "package h is\ngeneric (z : integer := 1);\nend package;\npackage w is new h;\n\
             package g is\ngeneric (package q is new h generic map (<>));\n\
             package i is new g generic map (q => q);\n",
            "m0.q",
            " generic map (q => w)",
        ),
    };
    let mut out = format!("package p is\n{before}");
    for x in 0..n {
        let next = (x + 1) % n;
        let _ = match maps {
            false => writeln!(
                out,
                "package m{x} is\ngeneric (package q{x} is new i.m{next} generic map (<>));\nend package;"
            ),
            true => writeln!(out, "package m{x} is new g generic map (q => i.m{next}.q);"),
        };
    }
    let (of, last) = match maps {
        false => ("gg.m0", "package mm is new gg.m0;"),
        true => ("h", ""),
    };
    let given = if maps { format!("gg.{formal}") } else { "mm".to_owned() };
    format!(
        "{out}end package;\npackage gg is new g{actual};\n{last}\nend package;\nuse work.p.all;\n\
         entity sub is\ngeneric (package a is new {of} generic map (<>));\nend entity;\n\
         architecture a of sub is\nbegin\nend architecture;\nuse work.p.all;\n\
         entity top is\nend entity;\narchitecture x of top is\nbegin\n\
         s : entity work.sub generic map ({given});\nend architecture;\n"
    )
}

/// The errors of a ring take work linear in its length, and are those at the
/// instance and, for interface packages, at the one without an actual.
#[test]
fn rings_through_an_instance_of_the_package_take_linear_work() {
    let run = || {
        for (maps, codes) in [(false, &["DT0218", "DT0351"][..]), (true, &["DT0218"][..])] {
            let work = |n| {
                let s = session(&ring(maps, n));
                s.count_steps();
                let r = s.elab(&ElabRequest::new("work", "top")).expect("a root");
                let mut found: Vec<&str> = r.diagnostics.iter().map(|(_, d)| d.code).collect();
                found.dedup();
                assert_eq!(found, codes, "{maps} {n}");
                s.take_steps().values().sum::<usize>() + s.take_executions().values().sum::<usize>()
            };
            let (a, b) = (work(50), work(200));
            assert!(a >= 50 && b <= a * 5, "{maps}: {a} for 50, {b} for 200");
        }
    };
    let thread = std::thread::Builder::new().stack_size(16 << 20).spawn(run);
    thread.expect("a thread").join().expect("no panic");
}

/// The resident memory of the process `id` in KiB, where the system tells it.
fn memory(id: u32) -> Option<u64> {
    let out = Command::new("ps").args(["-o", "rss=", "-p", &id.to_string()]).output().ok()?;
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

fn child(seed: u64) -> Option<String> {
    let name = module_path!().split_once("::").map_or("", |(_, m)| m);
    let name = format!("{name}::part_of_the_runaway_instances");
    let mut child = Command::new(std::env::current_exe().expect("the test binary"))
        .args([name.trim_start_matches("::"), "--exact", "--nocapture"])
        .env("RUNAWAY_SEED", seed.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("a child process");
    let (start, mut asked) = (Instant::now(), Instant::now());
    let mut stopped = None;
    while child.try_wait().expect("a status").is_none() {
        if start.elapsed() > LIMIT {
            stopped = Some("no end within the limit on time");
        } else if asked.elapsed() > Duration::from_millis(200) {
            asked = Instant::now();
            if memory(child.id()).is_some_and(|m| m > MEMORY) {
                stopped = Some("no end within the limit on memory");
            }
        }
        if stopped.is_some() {
            child.kill().expect("a child process to stop");
            break;
        }
        std::thread::sleep(Duration::from_millis(3));
    }
    let out = child.wait_with_output().expect("the output of the child");
    let text = String::from_utf8_lossy(&out.stdout);
    let result = text.lines().find_map(|l| l.strip_prefix("result "));
    match (stopped, result) {
        (Some(s), _) => Some(format!("seed {seed}: {s}")),
        (None, Some("none")) => None,
        (None, r) => Some(format!("seed {seed}: {}", r.unwrap_or("the process was aborted"))),
    }
}

/// `RUNAWAY_SEEDS=N` runs N seeds, `RUNAWAY_SHOW=N` prints the source of N.
#[test]
fn packages_that_hold_themselves_end_with_their_errors() {
    let number = |name| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok());
    if let Some(seed) = number("RUNAWAY_SHOW") {
        println!("{}", source(seed));
        return;
    }
    let seeds: Vec<u64> = (1..=number("RUNAWAY_SEEDS").unwrap_or(400)).collect();
    let all = pool::map(&seeds, |s| format!("seed {s}"), || (), |(), s| child(*s));
    let wrong: Vec<String> = all.into_iter().flatten().collect();
    println!("{} sources, {} faults", seeds.len(), wrong.len());
    assert!(wrong.is_empty(), "{}", wrong[..wrong.len().min(20)].join("\n"));
}
