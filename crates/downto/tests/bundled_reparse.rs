//! An edit of a user file re-runs no query on a bundled file. Every session
//! of a process shares the results for bundled files, so only a session
//! that starts from a cold store parses them itself and can show that an
//! edit does not parse them again: this file runs in a process of its own,
//! as one test.
use downto::SourceId;
use downto::api::Session;

/// A design that names NUMERIC_STD.
const IEEE_USER: &str = "\
library ieee;
use ieee.numeric_std.all;
entity e is
end entity;
architecture rtl of e is
begin
end architecture;
";

/// A package of the host.
const PKG: &str = "\
package pkg is
  constant width : integer := 8;
end package;
";

/// From a cold store, the session parses and summarises the host file and
/// the four bundled files the design reaches (STANDARD, TEXTIO,
/// STD_LOGIC_1164 and NUMERIC_STD). An edit of the host file, and a new
/// host file, parse and summarise that file alone: no bundled file is
/// parsed or summarised again.
#[test]
fn bundled_files_are_not_reparsed_on_user_edits() {
    let mut s = Session::default();
    s.set_file(SourceId(1), "e.vhd", "work", IEEE_USER);
    s.units();
    let first = s.take_executions();
    assert_eq!(first.get("parse"), Some(&5), "{first:?}");
    assert_eq!(first.get("file_units"), Some(&5), "{first:?}");
    let bundled = s.take_bundled_computations();
    assert_eq!(bundled.get("bundled parse"), Some(&4), "{bundled:?}");

    let edited = IEEE_USER.replace("begin\n", "  signal s : bit;\nbegin\n");
    s.set_file(SourceId(1), "e.vhd", "work", edited);
    s.units();
    let runs = s.take_executions();
    assert_eq!(runs.get("parse"), Some(&1), "{runs:?}");
    assert_eq!(runs.get("file_units"), Some(&1), "{runs:?}");
    assert_eq!(runs.get("library_units"), None, "{runs:?}");
    let bundled = s.take_bundled_computations();
    assert!(bundled.is_empty(), "{bundled:?}");

    // A new host file is parsed alone, too.
    s.set_file(SourceId(2), "p.vhd", "work", PKG);
    s.units();
    let runs = s.take_executions();
    assert_eq!(runs.get("parse"), Some(&1), "{runs:?}");
    assert_eq!(runs.get("file_units"), Some(&1), "{runs:?}");
    let bundled = s.take_bundled_computations();
    assert!(bundled.is_empty(), "{bundled:?}");
}
