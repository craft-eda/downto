-- An assertion violation or a report of severity NOTE or WARNING during an
-- evaluated call has no diagnostic, and evaluation continues (LRM 10.3,
-- 10.4): a report without a severity is a NOTE. ERROR and FAILURE are in
-- diag_calls.vhd.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.q package t.vhd
-- CHECK-NEXT: work.q package body t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.after_note = 1
-- CHECK-NEXT:   constant work.u.after_warning = 2
-- CHECK-NEXT:   constant work.u.after_reports = 3
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package q is
  function note_then (x : integer) return integer;
  function warning_then (x : integer) return integer;
  function reports_then (x : integer) return integer;
end package;
package body q is
  function note_then (x : integer) return integer is
  begin
    assert x < 0 report "note" severity note;
    return x;
  end function;
  function warning_then (x : integer) return integer is
  begin
    assert x < 0 report "warning" severity warning;
    return x;
  end function;
  function reports_then (x : integer) return integer is
  begin
    report "plain";
    report "warned" severity warning;
    return x;
  end function;
end package body;
use work.q.all;
package u is
  constant after_note : integer := note_then(1);
  constant after_warning : integer := warning_then(2);
  constant after_reports : integer := reports_then(3);
end package;
