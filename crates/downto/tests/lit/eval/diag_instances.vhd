-- Failures of an instance are reported at its instantiation (LRM 4.9,
-- 14.4.2.1): an actual outside the formal's subtype at the actual (DT0400,
-- `pn`), a declaration of the instance that fails with the instance's
-- generics at the name of the uninstantiated package with a note where
-- evaluation stopped (DT0402, `pz`), and a default that fails for a formal
-- left unassociated likewise (`pdflt`, LRM 6.5.6.2). A constant that reads
-- a failed declaration of an instance is an error without a report of its
-- own. The uninstantiated package reports nothing: its generics have no
-- value there.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT:   constant work.gp.k : deferred (generic)
-- CHECK-NEXT:   constant work.gp.q : deferred (generic)
-- CHECK-NEXT: work.pdflt package instance t.vhd
-- CHECK-NEXT: work.pn package instance t.vhd
-- CHECK-NEXT: work.pz package instance t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.a : error
-- CHECK-NEXT:   constant work.u.b : error
-- CHECK-NEXT:   constant work.u.c : error
-- CHECK-NEXT: t.vhd:209..211: error[DT0400]: value -1 is outside the range 0 to 2147483647 of natural
-- CHECK-NEXT: t.vhd:232..239: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:151..158: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:291..298: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:77..89: note: evaluation stopped here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (constant W : natural := 4; constant D : positive := 10 / (W - 4));
  constant K : natural := W + 1;
  constant Q : natural := 100 / W;
end;
package pn is new work.gp generic map (W => -1);
package pz is new work.gp generic map (W => 0, D => 1);
package pdflt is new work.gp generic map (W => 4);
package u is
  constant a : natural := work.pn.K;
  constant b : natural := work.pz.Q;
  constant c : natural := work.pdflt.D;
end;
