//! Repository tooling for downto: `cargo xtask <command>`.
//!
//! The reference tools NVC and GHDL are external programs expected on `PATH`,
//! at the versions pinned in [`util::PINNED`]. The pinned nixpkgs revision
//! provides both:
//!
//! ```text
//! nix shell github:NixOS/nixpkgs/f13cc2263db2091fb4650f8029eb334455cbde33#{nvc,ghdl} \
//!   -c cargo xtask reject
//! ```
mod bench;
mod bind_crosscheck;
mod clauses;
mod conform;
mod corpus;
mod fetch_ieee;
mod reject;
mod reject_record;
mod report;
mod test_time;
mod tool_facts;
mod util;
mod word;

const USAGE: &str = "\
usage: cargo xtask <command> [args]

commands:
  report                              print the requirement-to-example index
                                      and the clause coverage per status;
                                      fails on an unknown requirement or test
                                      and on a fault of docs/clauses.tsv
  corpus [DESIGN ...]                 analyse and elaborate the corpus with
                                      NVC and GHDL as VHDL-2008 and run its
                                      testbenches; a run passes if it exits 0, calls
                                      std.env.finish or std.env.stop within
                                      60 s of simulated time and prints its
                                      pass line; output that reproduces a
                                      tool's finish lines (textio, or a
                                      report with a line break) counts as a
                                      finish
  corpus --self-test                  check the run classifier against fake
                                      tools
  conform [--jobs N] [--write] [DESIGN[:N] ...]
                                      compare downto's elaboration facts with
                                      NVC's and GHDL's for every corpus top,
                                      reading generics through a wrapper of
                                      external names; write
                                      target/conform/summary.txt and fail when
                                      it differs from xtask/conform-expected.txt,
                                      or on a run of selected tops when their
                                      rows differ (--write records a full run)
  reject [--disputed] [CASE ...]      check that both tools reject every
                                      reject-corpus case as recorded
  reject --self-test                  check the reject classifier against
                                      fake tools
  reject-record MANIFEST LOGS [CASE ...]
                                      fill seeded and expect lines from logs
  fetch-ieee [DEST | --check-vendored]
                                      fetch the pinned IEEE sources and
                                      verify their SHA-256
  bind-crosscheck [FIXTURE ...]       compare bind fixtures with NVC and GHDL
  bench [--runs N] [--json PATH] [STAGE ...]
                                      build in release mode and report wall
                                      time, lines per second and peak memory
                                      of each stage over the bundled
                                      libraries and the corpus (min, median
                                      and max of N runs, default 5), and
                                      re-analysis after a one-line edit;
                                      --json also writes the results to PATH
  bench --self-test [--json PATH]     measure a fake stage and check the
                                      report shape
  test-time [--budget S] [--log PATH|-]
                                      run cargo test --workspace --locked, or
                                      read the output of a run, print the
                                      seconds of the build and of each test
                                      binary, and fail when the binaries take
                                      longer than the budget (default 240 s)
  tool-facts DESIGN [N]               extract the elaborated hierarchy of the
                                      Nth top of a corpus design (default 1)
                                      from NVC and GHDL as normalised facts
                                      and compare them
  word [--write]                      count the processes of every corpus top
                                      that the word stage lowers and refuses,
                                      by reason, and fail when they differ from
                                      xtask/word-expected.txt (--write records
                                      them)

Commands that run NVC or GHDL expect them on PATH at the pinned versions,
for example:
  nix shell github:NixOS/nixpkgs/f13cc2263db2091fb4650f8029eb334455cbde33#{nvc,ghdl} \\
    -c cargo xtask reject
";

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprint!("{USAGE}");
        std::process::exit(2);
    }
    let command = args.remove(0);
    let code = match command.as_str() {
        "report" => report::main(&args),
        "corpus" => corpus::main(&args),
        "reject" => reject::main(&args),
        "reject-record" => reject_record::main(&args),
        "fetch-ieee" => fetch_ieee::main(&args),
        "bind-crosscheck" => bind_crosscheck::main(&args),
        "bench" => bench::main(&args),
        "bench-child" => bench::child(&args),
        "test-time" => test_time::main(&args),
        "tool-facts" => tool_facts::main(&args),
        "conform" => conform::main(&args),
        "word" => word::main(&args),
        "help" | "-h" | "--help" => {
            print!("{USAGE}");
            0
        }
        _ => {
            eprintln!("xtask: unknown command {command}");
            eprint!("{USAGE}");
            2
        }
    };
    std::process::exit(code);
}
