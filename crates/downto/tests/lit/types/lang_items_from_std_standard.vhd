-- BOOLEAN, INTEGER, STRING and the other language-defined types are the
-- declarations of STD.STANDARD found by name (LRM 16.3).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.b : std.standard.boolean
-- CHECK-NEXT: constant work.p.i : std.standard.integer
-- CHECK-NEXT: constant work.p.s : std.standard.string
-- CHECK-NEXT: constant work.p.t : std.standard.time
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant b : boolean := true;
  constant i : integer := 0;
  constant s : string := "x";
  constant t : time := 1 ns;
end;
