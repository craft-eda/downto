-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- is the subtype of a signal whose attribute is used.
-- The cycle is reported once (DT0306); what is defined through it is of
-- unknown class and reports nothing more (LRM 9.4).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   type work.p.a : incomplete
-- CHECK-NEXT:   type work.p.b : array (0 to 1 : std.standard.integer) of work.p.a
-- CHECK-NEXT:     implicit "=" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT:     implicit "&" [work.p.b, work.p.b return work.p.b]
-- CHECK-NEXT:     implicit "&" [work.p.b, work.p.a return work.p.b]
-- CHECK-NEXT:     implicit "&" [work.p.a, work.p.b return work.p.b]
-- CHECK-NEXT:     implicit "&" [work.p.a, work.p.a return work.p.b]
-- CHECK-NEXT:   type work.p.a : array (0 to 1 : std.standard.integer) of work.p.b
-- CHECK-NEXT:     implicit "=" [work.p.a, work.p.a return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.p.a, work.p.a return std.standard.boolean]
-- CHECK-NEXT:     implicit "&" [work.p.a, work.p.a return work.p.a]
-- CHECK-NEXT:     implicit "&" [work.p.a, work.p.b return work.p.a]
-- CHECK-NEXT:     implicit "&" [work.p.b, work.p.a return work.p.a]
-- CHECK-NEXT:     implicit "&" [work.p.b, work.p.b return work.p.a]
-- CHECK-NEXT:   signal work.p.sg : work.p.b
-- CHECK-NEXT:   type work.p.r : integer range 0 to sg'length
-- CHECK-NEXT:     implicit "=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.p.r, work.p.r return work.p.r]
-- CHECK-NEXT:     implicit maximum [work.p.r, work.p.r return work.p.r]
-- CHECK-NEXT:     implicit to_string [work.p.r return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.p.r, work.p.r return work.p.r]
-- CHECK-NEXT:     implicit "-" [work.p.r, work.p.r return work.p.r]
-- CHECK-NEXT:     implicit "+" [work.p.r return work.p.r]
-- CHECK-NEXT:     implicit "-" [work.p.r return work.p.r]
-- CHECK-NEXT:     implicit "abs" [work.p.r return work.p.r]
-- CHECK-NEXT:     implicit "*" [work.p.r, work.p.r return work.p.r]
-- CHECK-NEXT:     implicit "/" [work.p.r, work.p.r return work.p.r]
-- CHECK-NEXT:     implicit "mod" [work.p.r, work.p.r return work.p.r]
-- CHECK-NEXT:     implicit "rem" [work.p.r, work.p.r return work.p.r]
-- CHECK-NEXT:     implicit "**" [work.p.r, std.standard.integer return work.p.r]
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a;
  type a is array (0 to 1) of b;
  signal sg : b;
  type r is range 0 to sg'length;
end;
