//! Packages instantiated inside themselves, in the bodies of their own
//! subprograms (LRM 1076-2008 4.9; DT0218), and packages whose subprograms
//! instantiate each other. No such instance has an end, so the design has to
//! stop at it. A source that does not end takes its process along, so each
//! part of them runs in a child process, on a small stack and with a time limit.
use downto::SourceId;
use downto::api::{ElabRequest, Session};
use std::fmt::Write as _;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

mod common;
use common::mutate::Rng;
use common::pool;

/// The type marks and the packages visible in a function, and whether the
/// function is of the package.
#[derive(Clone, Default)]
struct Scope {
    marks: Vec<String>,
    packages: Vec<(usize, bool)>,
}

struct Maker {
    rng: Rng,
    next: usize,
    /// Whether a package is instantiated inside itself.
    inside: bool,
}

impl Maker {
    fn function(&mut self, name: &str, sc: &Scope) -> String {
        let (mut decls, mut sum) = (String::new(), "n".to_owned());
        for _ in 0..self.rng.below(3) {
            let (g, inside) = sc.packages[self.rng.below(sc.packages.len())];
            self.inside |= inside;
            self.next += 1;
            let i = self.next;
            let mark = &sc.marks[self.rng.below(sc.marks.len())];
            let actual = ["1".to_owned(), format!("w{g} + 1")][usize::from(inside && self.rng.below(2) == 0)].clone();
            let _ = writeln!(decls, "package i{i} is new g{g} generic map (t{g} => {mark}, w{g} => {actual});");
            match self.rng.below(5) {
                0 => sum += &format!(" + i{i}.c{g}"),
                1 => {
                    let _ = writeln!(decls, "variable x{i} : i{i}.v{g};");
                }
                2 => {
                    let _ = writeln!(decls, "subtype s{i} is i{i}.v{g};\nvariable x{i} : s{i};");
                }
                _ => {}
            }
            for f in ["f", "h"] {
                if self.rng.below(2) == 0 {
                    sum += &format!(" + i{i}.{f}{g}(n)");
                }
            }
        }
        // A nested function has the instances of the one around it.
        if self.rng.below(4) == 0 {
            self.next += 1;
            let inner = format!("k{}", self.next);
            decls += &self.function(&inner, sc);
            sum += &format!(" + {inner}(n)");
        }
        let v = &sc.marks[self.rng.below(sc.marks.len())];
        format!(
            "function {name}(n : integer) return integer is\n{decls}variable y : {v};\nbegin\n return {sum};\nend;\n"
        )
    }

    /// The declaration and the body of a package, and of those in it.
    fn package(&mut self, sc: &Scope, depth: usize) -> (usize, String, String) {
        self.next += 1;
        let g = self.next;
        let mut sc = sc.clone();
        sc.marks.extend([format!("t{g}"), format!("v{g}")]);
        sc.packages.push((g, true));
        let mut spec = format!(
            "package g{g} is\ngeneric (type t{g}; w{g} : integer);\n\
             type v{g} is array (0 to 1) of t{g};\nconstant c{g} : integer := w{g} + 1;\n\
             function f{g}(n : integer) return integer;\nfunction h{g}(n : integer) return integer;\n"
        );
        let mut body = format!("package body g{g} is\n");
        for _ in 0..if depth > 0 { self.rng.below(3) } else { 0 } {
            let (n, s, b) = self.package(&sc, depth - 1);
            sc.packages.push((n, false));
            let mark = &sc.marks[self.rng.below(sc.marks.len())];
            self.next += 1;
            let i = self.next;
            let instance = format!("package i{i} is new g{n} generic map (t{n} => {mark}, w{n} => w{g} + 2);\n");
            match self.rng.below(3) {
                0 => {
                    spec += &(s + &instance);
                    body += &b;
                }
                1 => {
                    spec += &s;
                    body += &(b + &instance);
                }
                _ => body += &(s + &b + &instance),
            }
        }
        body += &self.function(&format!("f{g}"), &sc);
        body += &self.function(&format!("h{g}"), &sc);
        (g, spec + "end package;\n", body + "end package body;\n")
    }
}

/// A source, and whether it instantiates a package inside itself.
fn source(seed: u64) -> (String, bool) {
    let mut m = Maker { rng: Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1), next: 0, inside: false };
    let mut sc = Scope { marks: vec!["integer".into()], ..Scope::default() };
    let place = m.rng.below(5);
    // Two packages beside each other, whose bodies see each other.
    let (g, spec, body) = m.package(&sc, 2);
    let mut packages = spec;
    if place > 0 && m.rng.below(3) == 0 {
        sc.packages.push((g, false));
        let (q, s, b) = m.package(&sc, 1);
        let k = m.next + 1;
        // The body of the first instantiates the second.
        let end = body.rfind("end package body;").unwrap();
        let (head, _) = body.split_at(end);
        let head = head.replacen(
            &format!("function f{g}(n : integer) return integer is\n"),
            &format!(
                "function f{g}(n : integer) return integer is\n\
                 package i{k} is new g{q} generic map (t{q} => v{g}, w{q} => w{g} + 1);\n\
                 constant z{k} : integer := i{k}.f{q}(n);\n"
            ),
            1,
        );
        packages += &(s + &head + "end package body;\n" + &b);
    } else {
        packages += &body;
    }
    let within = if place == 0 { "work." } else { "" };
    let instances = format!(
        "package p1 is new {within}g{g} generic map (t{g} => bit, w{g} => 3);\n\
         package p2 is new {within}g{g} generic map (t{g} => boolean, w{g} => 5);\n"
    );
    let calls = format!("p1.f{g}(i) + p2.h{g}(i)");
    let entity = "entity top is port (i : in integer; o : out integer); end entity;\n\
                  architecture rtl of top is\n";
    let text = match place {
        0 => format!("{packages}{entity}{instances}begin\n o <= {calls};\nend;\n"),
        1 => format!("{entity}{packages}{instances}begin\n o <= {calls};\nend;\n"),
        2 => format!(
            "{entity}begin\nge : for z in 0 to 0 generate\n{packages}{instances}begin\n o <= {calls};\nend generate;\nend;\n"
        ),
        3 => format!(
            "{entity}begin\nprocess (i) is\n{packages}{instances}begin\n o <= {calls};\nend process;\nend;\n"
        ),
        _ => format!(
            "{entity}function ff(i : integer) return integer is\n{packages}{instances}begin\n return {calls};\nend;\n\
             begin\n o <= ff(i);\nend;\n"
        ),
    };
    (text, m.inside)
}

/// What is wrong with the design of a source.
fn fault(seed: u64) -> Option<String> {
    let (text, inside) = source(seed);
    let mut s = Session::default();
    s.set_file(SourceId(0), "t.vhd", "work", text.as_str());
    let report = s.design(&ElabRequest::new("work", "top")).unwrap();
    let mut codes = report.diagnostics.iter().map(|(_, d)| d.code);
    if let Some(c) = codes.clone().find(|c| !matches!(*c, "DT0218" | "DT0600")) {
        let (_, d) = report.diagnostics.iter().find(|(_, d)| d.code == c).unwrap();
        return Some(format!("{c} {}", d.message));
    }
    if codes.any(|c| c == "DT0218") != inside {
        return Some(format!("DT0218 is expected: {inside}"));
    }
    report.design.units.is_empty().then(|| "no design".to_owned())
}

const PART: u64 = 25;

/// Part of the test below: the seeds from `SELF_SEED`, in a child process.
#[test]
fn part_of_the_self_instances() {
    let Some(first) = std::env::var("SELF_SEED").ok().and_then(|v| v.parse::<u64>().ok()) else {
        return;
    };
    let run = move || {
        for seed in first..first + PART {
            println!("\nseed {seed}");
            if let Some(f) = fault(seed) {
                println!("\nfault {seed}: {f}");
            }
        }
        println!("\nall done");
    };
    let thread = std::thread::Builder::new().stack_size(2 << 20).spawn(run).unwrap();
    thread.join().unwrap();
}

/// What the child process for the seeds from `first` finds.
fn part(first: u64) -> Vec<String> {
    let name = module_path!().split_once("::").map_or("", |(_, m)| m);
    let name = format!("{name}::part_of_the_self_instances");
    let name = name.trim_start_matches("::");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact", "--nocapture"])
        .env("SELF_SEED", first.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut out = child.stdout.take().unwrap();
    let text = std::thread::spawn(move || std::io::read_to_string(&mut out).unwrap_or_default());
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > Duration::from_secs(60) {
            child.kill().unwrap();
            child.wait().unwrap();
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let text = text.join().unwrap();
    let lines = |of: &'static str| text.lines().filter(move |l| l.starts_with(of));
    let mut wrong: Vec<String> = lines("fault ").map(str::to_owned).collect();
    if lines("all done").next().is_none() {
        let last = lines("seed ").next_back().unwrap_or("nothing ran");
        wrong.push(format!("no end at {last}"));
    }
    wrong
}

/// `SELF_SEEDS=N` runs N seeds, `SELF_SHOW=N` prints the source of seed N.
#[test]
fn packages_inside_themselves_have_designs_that_end() {
    let number = |name| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok());
    if let Some(seed) = number("SELF_SHOW") {
        println!("{}", source(seed).0);
    }
    let count = number("SELF_SEEDS").unwrap_or(500);
    let firsts: Vec<u64> = (0..count.div_ceil(PART)).map(|i| i * PART + 1).collect();
    let all = pool::map(&firsts, |f| format!("seeds from {f}"), || (), |(), f| part(*f));
    let inside = (1..=count).filter(|s| source(*s).1).count();
    let wrong: Vec<String> = all.into_iter().flatten().collect();
    println!("{count} sources, {inside} with a package inside itself; {} faults", wrong.len());
    assert!(wrong.is_empty(), "{}", wrong[..wrong.len().min(12)].join("\n"));
}
