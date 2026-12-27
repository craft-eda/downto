//! The limit on the work of one elaboration (issue 300): a request ends
//! within the units of work the host allows, with one diagnostic, and the
//! same one whatever the session did before.
use downto::api::{ElabReport, ElabRequest, Session};
use downto::base::SourceId;
use downto::design::Binding;
use downto_testdata::pool;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

mod common;

const WORK: &str = "DT0471";

/// Three instances of two values and a leaf in each, whose constants call a
/// function, one of them in a generated block and one in a package instance.
const DESIGN: &str = "package f is
  function sum(n : natural) return natural;
end package;
package body f is
  function sum(n : natural) return natural is
    variable r : natural := 0;
  begin
    for i in 1 to n loop r := r + i; end loop;
    return r;
  end function;
end package body;
package g is
  generic (n : natural);
  constant c : natural := work.f.sum(n);
end package;
entity leaf is generic (n : natural); end entity;
architecture a of leaf is
  constant c : natural := work.f.sum(n);
begin
end architecture;
entity mid is generic (n : natural); end entity;
architecture a of mid is
  package i is new work.g generic map (n => n);
  signal s : bit_vector(0 to i.c);
begin
  l : entity work.leaf generic map (n => n + 1);
  b : for k in 0 to 1 generate
    constant c : natural := work.f.sum(k);
  begin
    p : process begin s(k) <= '0'; wait; end process;
  end generate;
end architecture;
entity top is generic (n : natural := 5); end entity;
architecture a of top is
begin
  x : entity work.mid generic map (n => n);
  y : entity work.mid generic map (n => n);
  z : entity work.mid generic map (n => n + 1);
end architecture;
";

fn session(text: &str) -> Session {
    let mut s = Session::default();
    s.set_file(SourceId(0), "t.vhd", "work", text);
    s
}

fn top() -> ElabRequest {
    ElabRequest::new("work", "top")
}

/// All a request for the hierarchy and one for the design give.
fn all(s: &Session, req: &ElabRequest) -> (ElabReport, String) {
    let elab = s.elab(req).expect("a root");
    let design = s.design(req).expect("a root");
    assert_eq!(elab.diagnostics.len(), {
        let of_elab = |d: &&(_, downto::api::Diagnostic)| d.1.code != "DT0600";
        design.diagnostics.iter().filter(of_elab).count()
    });
    (elab, downto::dump::design(&design))
}

fn text(r: &(ElabReport, String)) -> String {
    format!("{}{:?}{}{}", downto::dump::elab(&r.0), r.0.diagnostics, r.0.metrics.work, r.1)
}

fn codes(r: &ElabReport) -> Vec<&'static str> {
    r.diagnostics.iter().map(|(_, d)| d.code).collect()
}

/// With as many units as the elaboration takes, or more, the result is that
/// without a limit; with fewer there is one error, and what is shown is what
/// the whole result shows of the instances before it.
#[test]
fn every_limit_gives_the_whole_result_or_one_error_and_a_part() {
    let mut s = session(DESIGN);
    let whole = all(&s, &top());
    let n = whole.0.metrics.work;
    assert!(codes(&whole.0).is_empty(), "{:?}", whole.0.diagnostics);
    assert!(n > 100, "only {n} units are counted");
    let lines: Vec<&str> = whole.0.lines.iter().map(|l| l.text.as_str()).collect();
    let mut shown = Vec::new();
    for most in 0..n {
        s.set_max_work(Some(most));
        let part = all(&s, &top());
        assert_eq!(codes(&part.0), [WORK], "{most} of {n}");
        assert!(part.0.metrics.work <= most);
        // The lines of what is elaborated, in the order of the whole result.
        let (left_out, known): (Vec<_>, Vec<_>) = (part.0.lines.iter())
            .map(|l| l.text.as_str())
            .partition(|l| l.ends_with(": not elaborated"));
        assert!(!left_out.is_empty());
        let mut rest = lines.iter();
        assert!(known.iter().all(|k| rest.any(|l| l == k)), "{known:?}");
        assert!(part.0.facts.iter().all(|f| whole.0.facts.contains(f)));
        shown.push(part.0.metrics.instances);
    }
    assert!(shown.is_sorted());
    shown.dedup();
    // The root, x, its leaf, y, its leaf and z: y takes as much as x,
    // although their elaboration is shared.
    assert_eq!(shown, [0, 1, 2, 3, 4, 5, 6]);
    for most in [Some(n), Some(n + 1), Some(u64::MAX), None] {
        s.set_max_work(most);
        assert_eq!(text(&all(&s, &top())), text(&whole));
    }
}

/// The design has every instance that is left out, with an unknown binding
/// that cites the error, and the others as they are.
#[test]
fn the_design_cites_the_error_at_each_instance_left_out() {
    let mut s = session(DESIGN);
    let n = s.elab(&top()).unwrap().metrics.work;
    s.set_max_work(Some(n - 1));
    let report = s.design(&top()).unwrap();
    let design = &report.design;
    let unit = |name: &str| {
        let is = |u: &&downto::design::DesignUnit| u.unit.entity.as_str() == name;
        design.units.iter().filter(is).collect::<Vec<_>>()
    };
    let bound = |b: &Binding| !matches!(b, Binding::Unknown(_));
    let top = &unit("top")[0].unit;
    assert!(top.instances.iter().all(|i| bound(&i.binding)));
    let leaves: Vec<bool> = unit("mid").iter().map(|u| bound(&u.unit.instances[0].binding)).collect();
    assert_eq!(leaves, [true, false]);
    let cited = design.units.iter().flat_map(|u| &u.explanations);
    assert_eq!(cited.map(|e| e.code).collect::<Vec<_>>(), [WORK]);
}

/// The result with a limit is that of a new session after other requests,
/// other limits and edits: what the session holds already is counted as if it
/// were elaborated again.
#[test]
fn the_result_does_not_depend_on_earlier_requests() {
    let fresh = |text: &str, most, req: &ElabRequest| {
        let mut s = session(text);
        s.set_max_work(most);
        self::text(&all(&s, req))
    };
    let n = session(DESIGN).elab(&top()).unwrap().metrics.work;
    let edited = DESIGN.replace("r := r + i;", "r := r + i; r := r + 0;");
    assert!(session(&edited).elab(&top()).unwrap().metrics.work > n);
    let mut mid = ElabRequest::new("work", "mid");
    mid.generics = vec![("n".to_owned(), "5".to_owned())];
    for most in [n / 5, n / 2, n - 1, n] {
        let most = Some(most);
        let wanted = fresh(DESIGN, most, &top());
        let mut s = session(DESIGN);
        s.eval(true);
        all(&s, &top());
        all(&s, &mid);
        s.set_max_work(most);
        assert_eq!(text(&all(&s, &mid)), fresh(DESIGN, most, &mid));
        assert_eq!(text(&all(&s, &top())), wanted);
        assert_eq!(text(&all(&s, &top())), wanted);
        s.set_file(SourceId(0), "t.vhd", "work", edited.as_str());
        assert_eq!(text(&all(&s, &top())), fresh(&edited, most, &top()));
        s.set_file(SourceId(0), "t.vhd", "work", DESIGN);
        assert_eq!(text(&all(&s, &top())), wanted);
        s.set_max_work(Some(1));
        all(&s, &top());
        s.set_max_work(most);
        assert_eq!(text(&all(&s, &top())), wanted);
    }
}

/// That holds for the roots of the fixtures of elaboration and the design: a
/// session that did other work first counts the same and gives the same. One
/// fixture in 40 is taken, or one in `WORK_STRIDE`.
#[test]
fn fixtures_take_the_same_work_in_any_order() {
    let mut paths = Vec::new();
    for stage in ["elab", "design"] {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit");
        common::edits::lit_fixtures(&dir.join(stage), &mut paths);
    }
    paths.sort();
    let stride = std::env::var("WORK_STRIDE").map_or(40, |v| v.parse().unwrap());
    let paths: Vec<PathBuf> = paths.into_iter().step_by(stride).collect();
    let name = |p: &PathBuf| p.display().to_string();
    let counts = pool::map(&paths, name, || (), |(), path| {
        let source = std::fs::read_to_string(path).unwrap();
        let parts = common::edits::fixture_parts(&source);
        let fresh = || {
            let mut s = Session::default();
            for (i, (name, library, text)) in parts.iter().enumerate() {
                s.set_file(SourceId(i as u32), name, library, text.as_str());
            }
            s
        };
        let roots: Vec<ElabRequest> = (parts.iter())
            .flat_map(|(_, library, text)| {
                let words = |l: &str| l.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
                let entities = text.lines().map(words);
                let entities = entities.filter(|w| w.len() > 2 && w[0] == "entity" && w[2] == "is");
                entities.map(move |w| ElabRequest::new(library, &w[1]))
            })
            .map(|mut r| {
                // Some fixtures recurse without end.
                (r.max_depth, r.max_instances) = (6, 200);
                r
            })
            .collect();
        let mut used = fresh();
        used.eval(true);
        for r in roots.iter().rev() {
            let _ = used.design(r);
        }
        let mut count = 0;
        for r in &roots {
            let new = fresh();
            let Ok(whole) = new.elab(r) else { continue };
            let work = whole.metrics.work;
            if work == 0 {
                // A configuration that is rejected.
                continue;
            }
            count += 1;
            for most in [None, Some(work), Some(work - 1), Some(work / 2)] {
                let mut new = fresh();
                new.set_max_work(most);
                used.set_max_work(most);
                let (a, b) = (all(&new, r), all(&used, r));
                assert_eq!(self::text(&a), self::text(&b), "{} {most:?}", r.unit);
                let over = most.is_some_and(|m| m < work);
                let errors = codes(&a.0).iter().filter(|c| **c == WORK).count();
                assert_eq!(errors, usize::from(over), "{} {most:?} of {work}", r.unit);
                if !over {
                    assert_eq!(a.0.lines, whole.lines, "{}", r.unit);
                }
            }
        }
        count
    });
    let count: usize = counts.iter().sum();
    assert!(count > paths.len() / 2, "only {count} roots");
}

/// A hierarchy whose external names are bound is elaborated as a whole or not
/// at all: before they are bound, what reads them has no value.
#[test]
fn a_hierarchy_with_external_names_is_whole_or_absent() {
    let text = "entity leaf is end entity;
architecture a of leaf is
  constant c : natural := 3;
begin
end architecture;
package p is constant c : natural; end package;
package body p is constant c : natural := 4; end package body;
entity top is end entity;
architecture a of top is
begin
  x : entity work.leaf;
  b : block
    constant d : natural := << constant .top.x.c : natural >> + work.p.c;
    signal s : bit_vector(1 to d);
  begin
  end block;
  y : entity work.leaf;
end architecture;
";
    let mut s = session(text);
    let whole = all(&s, &top());
    let n = whole.0.metrics.work;
    assert!(downto::dump::elab(&whole.0).contains("(1 to 7)"), "{whole:?}");
    for most in 0..n {
        s.set_max_work(Some(most));
        let (elab, design) = all(&s, &top());
        assert_eq!(codes(&elab), [WORK], "{most} of {n}");
        assert_eq!(downto::dump::elab(&elab), "top: not elaborated\n");
        assert!(!design.contains("unit"), "{design}");
    }
    s.set_max_work(Some(n));
    assert_eq!(self::text(&all(&s, &top())), self::text(&whole));
}

/// Work within one instance is bounded too: a call that goes on, generated
/// blocks, array elements and a recursion of two instances at each level.
#[test]
fn each_kind_of_work_is_counted() {
    let calls = "function f(n : natural) return natural is
  variable r : natural := 0;
begin
  while r < 1000000 loop r := r + 1; end loop;
  return r + n;
end function;
constant c : natural := f(n);";
    let arrays = "constant c : bit_vector(0 to 1000000 + n) := (others => '0');";
    let blocks = "begin b : for i in 0 to 100000 * n generate end generate;";
    let both = "begin l : if n < 40 generate
  x : entity work.top generic map (n => n + 1);
  y : entity work.top generic map (n => n + 1);
end generate;";
    for (body, instances) in [(calls, 0), (arrays, 0), (blocks, 0), (both, 9)] {
        let begin = if body.starts_with("begin") { "" } else { "begin" };
        let mut s = session(&format!(
            "entity top is generic (n : natural := 1); end entity;\narchitecture a of top is\n{body}\n{begin}\nend architecture;\n"
        ));
        s.set_max_work(Some(1_000));
        let start = Instant::now();
        let r = s.elab(&top()).unwrap();
        assert_eq!(codes(&r), [WORK], "{body}");
        assert!(r.metrics.instances >= instances && r.metrics.instances <= 1_000, "{body}");
        assert!(start.elapsed() < Duration::from_secs(20), "{body}");
    }
}

/// The variable that tells a child process to run.
const TASK: &str = "DOWNTO_WORK_TASK";

/// The package of issue 301, which instantiates itself by way of an instance
/// in itself: each instance names a longer one.
const ENDLESS: &str = "package inner is
  package h is
    generic (k : integer := 1);
    package i is new h;
    package g is
      generic (z : integer := 1);
      package j is new i.gg;
      package m is
        generic (package ip is new j.m generic map (<>));
      end package;
    end package;
    package gg is new g;
  end package;
  package hh is new h;
  package mm is new hh.gg.m;
end package;
entity sub is
  generic (package c is new work.inner.hh.gg.m generic map (<>));
end entity;
architecture a of sub is
begin
end architecture;
entity top is end entity;
architecture x of top is
begin
  s : entity work.sub generic map (work.inner.mm);
end architecture;
";

/// What the child process does; nothing in the process of the test run.
#[test]
fn child() {
    if std::env::var(TASK).is_err() {
        return;
    }
    let mut s = session(ENDLESS);
    s.set_max_work(Some(20_000));
    let (elab, _) = all(&s, &top());
    let errors = codes(&elab);
    assert_eq!(errors.iter().filter(|c| **c == WORK).count(), 1, "{errors:?}");
    assert!(errors.contains(&"DT0218"), "{errors:?}");
}

/// The resident memory of a process in KiB, where `ps` tells.
fn memory(id: u32) -> u64 {
    let out = Command::new("ps").args(["-o", "rss=", "-p", &id.to_string()]).output();
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned());
    text.ok().and_then(|t| t.parse().ok()).unwrap_or(0)
}

/// An elaboration that would go on without end stops at the limit, in a
/// bounded time and memory.
#[test]
fn an_endless_elaboration_ends_at_the_limit() {
    let mut run = Command::new(std::env::current_exe().expect("the test binary"))
        .args(["work::child", "--exact"])
        .env(TASK, "1")
        .stdout(Stdio::null())
        .spawn()
        .expect("a child process");
    let start = Instant::now();
    loop {
        if let Some(status) = run.try_wait().expect("the child process") {
            assert!(status.success(), "{status}");
            return;
        }
        let (took, used) = (start.elapsed(), memory(run.id()));
        if took > Duration::from_secs(60) || used > 1 << 20 {
            let _ = run.kill();
            let _ = run.wait();
            panic!("still running after {took:?} with {used} KiB");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
