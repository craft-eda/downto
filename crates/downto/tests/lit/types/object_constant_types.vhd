-- Constants are typed by their subtype indications; the default
-- expression plays no part (LRM 6.4.2.2).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.a : std.standard.integer
-- CHECK-NEXT: constant work.p.b : std.standard.natural range 0 to 9 (base std.standard.integer)
-- CHECK-NEXT: constant work.p.s : std.standard.string
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant a : integer := 3;
  constant b : natural range 0 to 9 := 4;
  constant s : string := "abc";
end;
