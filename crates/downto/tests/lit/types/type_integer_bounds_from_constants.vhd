-- Bounds may be locally static expressions over constants of an integer
-- type; the type is still an integer type.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.lo : std.standard.integer
-- CHECK-NEXT: constant work.p.hi : std.standard.integer
-- CHECK-NEXT: type work.p.mid : integer range lo to hi
-- CHECK-NEXT: implicit "=" [work.p.mid, work.p.mid return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.mid, work.p.mid return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.mid, work.p.mid return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.mid, work.p.mid return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.mid, work.p.mid return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.mid, work.p.mid return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.mid, work.p.mid return work.p.mid]
-- CHECK-NEXT: implicit maximum [work.p.mid, work.p.mid return work.p.mid]
-- CHECK-NEXT: implicit to_string [work.p.mid return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.mid, work.p.mid return work.p.mid]
-- CHECK-NEXT: implicit "-" [work.p.mid, work.p.mid return work.p.mid]
-- CHECK-NEXT: implicit "+" [work.p.mid return work.p.mid]
-- CHECK-NEXT: implicit "-" [work.p.mid return work.p.mid]
-- CHECK-NEXT: implicit "abs" [work.p.mid return work.p.mid]
-- CHECK-NEXT: implicit "*" [work.p.mid, work.p.mid return work.p.mid]
-- CHECK-NEXT: implicit "/" [work.p.mid, work.p.mid return work.p.mid]
-- CHECK-NEXT: implicit "mod" [work.p.mid, work.p.mid return work.p.mid]
-- CHECK-NEXT: implicit "rem" [work.p.mid, work.p.mid return work.p.mid]
-- CHECK-NEXT: implicit "**" [work.p.mid, std.standard.integer return work.p.mid]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant lo : integer := 2;
  constant hi : integer := 2 * lo + 7;
  type mid is range lo to hi;
end;
