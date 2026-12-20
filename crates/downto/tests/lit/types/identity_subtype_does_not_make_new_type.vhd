-- Subtypes share the identity of their base type: the implicit operations
-- belong to the type, not the subtype (LRM 5.1).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.t : integer range 0 to 9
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
-- CHECK-NEXT: subtype work.p.s : work.p.t range 0 to 3
-- CHECK-NEXT: constant work.p.a : work.p.s (base work.p.t)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t is range 0 to 9;
  subtype s is t range 0 to 3;
  constant a : s := 0;
end;
