//! The limit on the work of one elaboration (issue 300): a request ends
//! within the units of work the host allows, with one diagnostic, and the
//! same one whatever the session did before.
use downto::api::{ElabReport, ElabRequest, Session};
use downto::base::SourceId;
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

/// Every limit from none to one more than the elaboration takes gives the
/// whole result, from the units it takes on, or nothing of the hierarchy and
/// one error. The whole result.
fn whole_or_nothing(text: &str) -> ElabReport {
    let mut s = session(text);
    let whole = all(&s, &top());
    let n = whole.0.metrics.work;
    assert!(!codes(&whole.0).contains(&WORK));
    for most in 0..n {
        s.set_max_work(Some(most));
        absent(&all(&s, &top()), &whole.0, &format!("{most} of {n}"));
    }
    for most in [Some(n), Some(n + 1), Some(u64::MAX), None] {
        s.set_max_work(most);
        assert_eq!(self::text(&all(&s, &top())), self::text(&whole), "{most:?} of {n}");
    }
    whole.0
}

/// Nothing of the hierarchy is in `r`: its one line says so, one error is
/// that of the limit, and every other diagnostic is one of `whole`.
fn absent((elab, design): &(ElabReport, String), whole: &ElabReport, what: &str) {
    let lines: Vec<&str> = elab.lines.iter().map(|l| l.text.as_str()).collect();
    assert!(matches!(lines[..], [l] if l.ends_with(": not elaborated")), "{what}: {lines:?}");
    assert!(elab.facts.is_empty(), "{what}");
    assert_eq!((elab.metrics.instances, elab.metrics.work), (0, 0), "{what}");
    assert!(!design.contains("unit "), "{what}: {design}");
    let (limit, others): (Vec<_>, Vec<_>) =
        elab.diagnostics.iter().partition(|(_, d)| d.code == WORK);
    assert_eq!(limit.len(), 1, "{what}");
    assert_eq!(limit[0].1.severity, downto::api::Severity::Error);
    assert!(others.iter().all(|d| whole.diagnostics.contains(d)), "{what}: {others:?}");
}

/// With as many units as the elaboration takes, or more, the result is that
/// without a limit; with fewer nothing is elaborated.
#[test]
fn every_limit_gives_the_whole_result_or_nothing() {
    let whole = whole_or_nothing(DESIGN);
    assert!(codes(&whole).is_empty(), "{:?}", whole.diagnostics);
    assert!(whole.metrics.work > 100, "only {} units are counted", whole.metrics.work);
}

/// So it is where a call is answered without its body: the units of that
/// answer that the limit does not hold use it up, although the body would take
/// fewer, and those of an answer that is given up for the body stay counted.
#[test]
fn a_limit_does_not_change_how_a_call_is_answered() {
    let whole = whole_or_nothing(
        "library ieee; use ieee.std_logic_1164.all; use ieee.numeric_std.all;
entity top is generic (n : natural := 40); end entity;
architecture a of top is
  constant v : std_logic_vector(1 to n) := (others => 'X');
  constant p : boolean := is_x(v);
  constant q : boolean := is_x(v);
  constant u : unsigned(1 to n) := unsigned(v);
  constant i : natural := to_integer(u(1 to 8));
  constant r : unsigned(1 to n) := u + 1;
begin
end architecture;
",
    );
    assert!(whole.lines.iter().any(|l| l.text == "constant p : boolean = true"), "{whole:?}");
}

/// So it is where an external name or a library package makes the walk start
/// again, wherever in the hierarchy it is: a walk that ends at the limit
/// before it meets the name leaves the hierarchy as absent as one after it.
#[test]
fn a_hierarchy_with_external_names_is_whole_or_absent() {
    let values = "entity leaf is end entity;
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
    assert!(downto::dump::elab(&whole_or_nothing(values)).contains("(1 to 7)"));
    let drivers = "entity leaf is end entity;
architecture a of leaf is signal q : bit; begin q <= '1'; end architecture;
entity drv is end entity;
architecture a of drv is
begin
  << signal .top.s : bit >> <= '1';
  << signal .top.x.q : bit >> <= '1';
end architecture;
entity top is end entity;
architecture a of top is
  signal s : bit;
begin
  s <= '0';
  x : entity work.leaf;
  y : entity work.drv;
end architecture;
";
    assert_eq!(codes(&whole_or_nothing(drivers)), ["DT0458", "DT0458"]);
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

/// What `run` counts for every `stride`th fixture of elaboration and the
/// design, of a new session with its files and the entities in it.
fn for_each_root(
    stride: usize,
    run: impl Fn(&dyn Fn() -> Session, &[ElabRequest]) -> usize + Sync,
) -> usize {
    let mut paths = Vec::new();
    for stage in ["elab", "design"] {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit");
        common::edits::lit_fixtures(&dir.join(stage), &mut paths);
    }
    paths.sort();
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
        run(&fresh, &roots)
    });
    let count: usize = counts.iter().sum();
    assert!(count > paths.len() / 2, "only {count} roots");
    count
}

/// That holds for the roots of the fixtures of elaboration and the design: a
/// session that did other work first counts the same and gives the same. One
/// fixture in 40 is taken, or one in `WORK_STRIDE`.
#[test]
fn fixtures_take_the_same_work_in_any_order() {
    let stride = std::env::var("WORK_STRIDE").map_or(40, |v| v.parse().unwrap());
    for_each_root(stride, |fresh, roots| {
        let mut used = fresh();
        used.eval(true);
        for r in roots.iter().rev() {
            let _ = used.design(r);
        }
        let mut count = 0;
        for r in roots {
            let Ok(whole) = fresh().elab(r) else { continue };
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
                if most.is_none_or(|m| m >= work) {
                    assert_eq!(a.0.lines, whole.lines, "{}", r.unit);
                } else {
                    absent(&a, &whole, &format!("{} {most:?} of {work}", r.unit));
                }
            }
        }
        count
    });
}

/// The limit is on the count of the walk; what is executed to find it passed
/// can be more, as an instance that reads an object of one below while both
/// are elaborated waits for it with a limit of its own. The units executed are
/// at most those of one limit for each level of instances and one for the
/// walk, and a chain of such reads takes near that many.
#[test]
fn nested_reads_take_one_limit_for_each_level() {
    use std::fmt::Write;
    const LIMIT: u64 = 20_000;
    for levels in [1, 4, 12] {
        let mut text = "package f is function spin(n : natural) return natural; end package;
package body f is
  function spin(n : natural) return natural is
    variable r : natural := 0;
  begin
    while r < n loop r := r + 1; end loop;
    return r;
  end function;
end package body;
entity e0 is end entity;
architecture a of e0 is begin
  b : block constant k : natural := 3; begin end block;
end architecture;
"
        .to_owned();
        for i in 1..=levels {
            // The constant of the instance below, by its path from the root.
            let below = format!(".top{}.b.k", ".u".repeat(levels - i + 2));
            write!(
                text,
                "entity e{i} is end entity;
architecture a of e{i} is begin
  u : entity work.e{};
  b : block
    constant s : natural := work.f.spin(<< constant .top.n : natural >>);
    constant k : natural := << constant {below} : natural >>;
  begin end block;
end architecture;
",
                i - 1
            )
            .unwrap();
        }
        write!(
            text,
            "entity top is end entity;
architecture a of top is constant n : natural := 5000; begin
  u : entity work.e{levels};
end architecture;
"
        )
        .unwrap();
        let mut s = session(&text);
        s.set_max_work(Some(LIMIT));
        s.count_steps();
        let r = s.elab(&top()).unwrap();
        let took = s.take_steps()["elab work"] as u64;
        // The root, the entities of the chain and the one below them.
        let instances = levels as u64 + 2;
        assert!(took <= (instances + 1) * LIMIT, "{took} at {levels} levels");
        if levels > 1 {
            assert_eq!(codes(&r), [WORK]);
            assert!(took > levels as u64 * LIMIT / 2, "{took} at {levels} levels");
        }
    }
}

/// For every root of the fixtures of elaboration and the design, a limit gives
/// the result without one or nothing, so a larger one never gives less.
#[test]
fn a_larger_limit_never_gives_less() {
    let counts = for_each_root(1, |fresh, roots| {
        let mut s = fresh();
        let mut count = 0;
        for r in roots {
            s.set_max_work(None);
            let Ok(whole) = s.elab(r) else { continue };
            let n = whole.metrics.work;
            if n == 0 {
                // A configuration that is rejected.
                continue;
            }
            count += 1;
            for most in [0, n / 4, n / 2, n - n.div_ceil(4), n - 1, n, n + 1] {
                s.set_max_work(Some(most));
                let part = s.elab(r).expect("a root");
                let what = format!("{} {most} of {n}", r.unit);
                if most < n {
                    let design = s.design(r).expect("a root");
                    absent(&(part, downto::dump::design(&design)), &whole, &what);
                } else {
                    assert_eq!(part.lines, whole.lines, "{what}");
                    assert_eq!(part.facts, whole.facts, "{what}");
                    assert_eq!(part.diagnostics, whole.diagnostics, "{what}");
                    assert_eq!(part.metrics, whole.metrics, "{what}");
                }
            }
        }
        count
    });
    assert!(counts > 1_000, "only {counts} roots");
}

/// Work within one instance is counted too: a call that goes on, generated
/// blocks, array elements, a recursion of two instances at each level, and
/// arrays that operators, conversions and assignments make of others.
#[test]
fn each_kind_of_work_is_counted() {
    let loops = "function f(n : natural) return natural is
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
    for body in [loops, arrays, blocks, both] {
        ends(body, 1_000);
    }
    // 1000 elements, made anew by each of 100 constants; the array they are
    // made of takes a hundredth of the limit.
    let made = |what: &str| {
        format!(
            "type t is array (natural range <>) of bit;
type r is record x, y : bit; end record;
type rs is array (natural range <>) of r;
function set(v : bit_vector) return bit_vector is
  variable w : bit_vector(1 to v'length) := v;
begin
  w(1) := '1'; return w;
end function;
constant v : bit_vector(1 to 1000 * n) := (others => '1');
constant q : rs(1 to 1000 * n) := (others => (others => '1'));
begin b : for i in 1 to 100 generate
  constant c : {what};
begin end generate;"
        )
    };
    for what in [
        "bit_vector(1 to 1000) := not v",
        "bit_vector(1 to 1000) := v xor v",
        "bit_vector(1 to 1000) := v and '1'",
        "bit_vector(1 to 1000) := v sll 1",
        "bit_vector(1 to 1001) := v & '1'",
        "bit_vector(1 to 999) := v(2 to 1000)",
        "bit_vector(0 to 999) := v",
        "t(1 to 1000) := t(v)",
        "bit_vector(1 to 1000) := set(v)",
        "rs(0 to 999) := q",
        "boolean := v = v",
    ] {
        ends(&made(what), 60_000);
        let mut s = session(&entity(&made(what)));
        s.set_max_work(Some(1_000_000));
        assert!(codes(&s.elab(&top()).unwrap()).is_empty(), "{what}");
    }
}

/// The root design entity whose architecture has `body`.
fn entity(body: &str) -> String {
    let begin = if body.lines().any(|l| l.starts_with("begin b") || l.starts_with("begin l")) {
        ""
    } else {
        "begin"
    };
    format!(
        "entity top is generic (n : natural := 1); end entity;\narchitecture a of top is\n{body}\n{begin}\nend architecture;\n"
    )
}

/// The elaboration of `body` ends at the limit of `most` units.
fn ends(body: &str, most: u64) {
    let mut s = session(&entity(body));
    s.set_max_work(Some(most));
    let start = Instant::now();
    let r = s.elab(&top()).unwrap();
    assert_eq!(codes(&r), [WORK], "{body}");
    assert!(start.elapsed() < Duration::from_secs(20), "{body}");
}

/// The variable that tells a child process what to run.
const TASK: &str = "DOWNTO_WORK_TASK";

/// The package of issue 301, which instantiates itself by way of an instance
/// in itself: its errors end it, not the limit.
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

/// Constants outside calls, each twice as long as the one before.
fn doubled() -> String {
    let more = (1..=30).map(|i| {
        let k = i - 1;
        format!("constant a{i} : bit_vector := a{k} & a{k};\n")
    });
    entity(&format!(
        "constant a0 : bit_vector := (1 to 8 * n => '1');\n{}",
        more.collect::<String>()
    ))
}

/// Constants of a million elements each, made of another by an operator.
fn negated() -> String {
    let more = (0..300).map(|i| format!("constant c{i} : bit_vector := not a;\n"));
    entity(&format!(
        "constant a : bit_vector(1 to 1000000 * n) := (others => '1');\n{}",
        more.collect::<String>()
    ))
}

/// What the child process does; nothing in the process of the test run.
#[test]
fn child() {
    let Ok(task) = std::env::var(TASK) else {
        return;
    };
    let (text, most) = match task.as_str() {
        "endless" => (ENDLESS.to_owned(), 20_000),
        "doubled" => (doubled(), 10_000),
        _ => (negated(), 2_000_000),
    };
    let mut s = session(&text);
    s.set_max_work(Some(most));
    let (elab, _) = all(&s, &top());
    let errors = codes(&elab);
    if task == "endless" {
        assert_eq!(errors, ["DT0218", "DT0354", "DT0351"]);
        return;
    }
    assert_eq!(errors.iter().filter(|c| **c == WORK).count(), 1, "{errors:?}");
    assert!(!errors.contains(&"DT0218"), "{errors:?}");
}

/// The resident memory of a process in KiB, where `ps` tells.
fn memory(id: u32) -> u64 {
    let out = Command::new("ps").args(["-o", "rss=", "-p", &id.to_string()]).output();
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned());
    text.ok().and_then(|t| t.parse().ok()).unwrap_or(0)
}

/// Run `task` in a child process, in a bounded time and memory.
fn watched(task: &str, mib: u64) {
    let mut run = Command::new(std::env::current_exe().expect("the test binary"))
        .args(["work::child", "--exact"])
        .env(TASK, task)
        .stdout(Stdio::null())
        .spawn()
        .expect("a child process");
    let start = Instant::now();
    loop {
        if let Some(status) = run.try_wait().expect("the child process") {
            assert!(status.success(), "{task}: {status}");
            return;
        }
        let (took, used) = (start.elapsed(), memory(run.id()));
        if took > Duration::from_secs(60) || used > mib << 10 {
            let _ = run.kill();
            let _ = run.wait();
            panic!("{task}: still running after {took:?} with {used} KiB");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A package that leads back to itself ends with its own errors, in a bounded
/// time and memory, and never reaches the limit.
#[test]
fn a_package_that_leads_back_ends_with_its_errors() {
    watched("endless", 1024);
}

/// Arrays that grow or add up outside calls are held to the limit as well.
#[test]
fn array_elements_outside_calls_end_at_the_limit() {
    watched("doubled", 256);
    watched("negated", 256);
}
