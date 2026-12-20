-- The bounds of an integer or floating type definition must both be of
-- some integer type or both of some floating type (LRM 5.2.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.t : integer range 0 to 1.5
-- CHECK-NEXT: implicit "=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.t, work.p.t return work.p.t]
-- CHECK-NEXT: implicit maximum [work.p.t, work.p.t return work.p.t]
-- CHECK-NEXT: implicit to_string [work.p.t return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.t, work.p.t return work.p.t]
-- CHECK-NEXT: implicit "-" [work.p.t, work.p.t return work.p.t]
-- CHECK-NEXT: implicit "+" [work.p.t return work.p.t]
-- CHECK-NEXT: implicit "-" [work.p.t return work.p.t]
-- CHECK-NEXT: implicit "abs" [work.p.t return work.p.t]
-- CHECK-NEXT: implicit "*" [work.p.t, work.p.t return work.p.t]
-- CHECK-NEXT: implicit "/" [work.p.t, work.p.t return work.p.t]
-- CHECK-NEXT: implicit "mod" [work.p.t, work.p.t return work.p.t]
-- CHECK-NEXT: implicit "rem" [work.p.t, work.p.t return work.p.t]
-- CHECK-NEXT: implicit "**" [work.p.t, std.standard.integer return work.p.t]
-- CHECK-NEXT: t.vhd:31..39: error[DT0312]: the bounds of a range type definition must both be integer or both floating
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t is range 0 to 1.5;
end;
