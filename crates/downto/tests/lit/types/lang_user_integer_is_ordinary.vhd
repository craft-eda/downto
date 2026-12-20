-- A user type named INTEGER is an ordinary type: it is not the INTEGER of
-- STD.STANDARD, and does not replace it as the exponent type.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.integer : integer range 0 to 100
-- CHECK-NEXT: implicit "=" [work.p.integer, work.p.integer return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.integer, work.p.integer return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.integer, work.p.integer return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.integer, work.p.integer return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.integer, work.p.integer return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.integer, work.p.integer return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.integer, work.p.integer return work.p.integer]
-- CHECK-NEXT: implicit maximum [work.p.integer, work.p.integer return work.p.integer]
-- CHECK-NEXT: implicit to_string [work.p.integer return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.integer, work.p.integer return work.p.integer]
-- CHECK-NEXT: implicit "-" [work.p.integer, work.p.integer return work.p.integer]
-- CHECK-NEXT: implicit "+" [work.p.integer return work.p.integer]
-- CHECK-NEXT: implicit "-" [work.p.integer return work.p.integer]
-- CHECK-NEXT: implicit "abs" [work.p.integer return work.p.integer]
-- CHECK-NEXT: implicit "*" [work.p.integer, work.p.integer return work.p.integer]
-- CHECK-NEXT: implicit "/" [work.p.integer, work.p.integer return work.p.integer]
-- CHECK-NEXT: implicit "mod" [work.p.integer, work.p.integer return work.p.integer]
-- CHECK-NEXT: implicit "rem" [work.p.integer, work.p.integer return work.p.integer]
-- CHECK-NEXT: implicit "**" [work.p.integer, std.standard.integer return work.p.integer]
-- CHECK-NEXT: constant work.p.one : work.p.integer
-- CHECK-NEXT: constant work.p.std_one : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type integer is range 0 to 100;
  constant one : integer := 1;
  constant std_one : std.standard.integer := 1;
end;
