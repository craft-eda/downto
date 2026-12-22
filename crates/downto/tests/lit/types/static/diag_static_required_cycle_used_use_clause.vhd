-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- is made visible in another package by a use clause, or named there through an alias.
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
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NEXT:   subtype work.q.s : work.p.b
-- CHECK-NEXT:   alias work.q.al : type work.p.b
-- CHECK-NEXT:     brings "=" "/=" "&"
-- CHECK-NEXT:   subtype work.q.t : work.p.b
-- CHECK-NEXT:   type work.q.r1 : integer range 0 to s'length
-- CHECK-NEXT:     implicit "=" [work.q.r1, work.q.r1 return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.q.r1, work.q.r1 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.q.r1, work.q.r1 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.q.r1, work.q.r1 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.q.r1, work.q.r1 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.q.r1, work.q.r1 return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.q.r1, work.q.r1 return work.q.r1]
-- CHECK-NEXT:     implicit maximum [work.q.r1, work.q.r1 return work.q.r1]
-- CHECK-NEXT:     implicit to_string [work.q.r1 return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.q.r1, work.q.r1 return work.q.r1]
-- CHECK-NEXT:     implicit "-" [work.q.r1, work.q.r1 return work.q.r1]
-- CHECK-NEXT:     implicit "+" [work.q.r1 return work.q.r1]
-- CHECK-NEXT:     implicit "-" [work.q.r1 return work.q.r1]
-- CHECK-NEXT:     implicit "abs" [work.q.r1 return work.q.r1]
-- CHECK-NEXT:     implicit "*" [work.q.r1, work.q.r1 return work.q.r1]
-- CHECK-NEXT:     implicit "/" [work.q.r1, work.q.r1 return work.q.r1]
-- CHECK-NEXT:     implicit "mod" [work.q.r1, work.q.r1 return work.q.r1]
-- CHECK-NEXT:     implicit "rem" [work.q.r1, work.q.r1 return work.q.r1]
-- CHECK-NEXT:     implicit "**" [work.q.r1, std.standard.integer return work.q.r1]
-- CHECK-NEXT:   type work.q.r2 : integer range 0 to t'length
-- CHECK-NEXT:     implicit "=" [work.q.r2, work.q.r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.q.r2, work.q.r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.q.r2, work.q.r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.q.r2, work.q.r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.q.r2, work.q.r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.q.r2, work.q.r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.q.r2, work.q.r2 return work.q.r2]
-- CHECK-NEXT:     implicit maximum [work.q.r2, work.q.r2 return work.q.r2]
-- CHECK-NEXT:     implicit to_string [work.q.r2 return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.q.r2, work.q.r2 return work.q.r2]
-- CHECK-NEXT:     implicit "-" [work.q.r2, work.q.r2 return work.q.r2]
-- CHECK-NEXT:     implicit "+" [work.q.r2 return work.q.r2]
-- CHECK-NEXT:     implicit "-" [work.q.r2 return work.q.r2]
-- CHECK-NEXT:     implicit "abs" [work.q.r2 return work.q.r2]
-- CHECK-NEXT:     implicit "*" [work.q.r2, work.q.r2 return work.q.r2]
-- CHECK-NEXT:     implicit "/" [work.q.r2, work.q.r2 return work.q.r2]
-- CHECK-NEXT:     implicit "mod" [work.q.r2, work.q.r2 return work.q.r2]
-- CHECK-NEXT:     implicit "rem" [work.q.r2, work.q.r2 return work.q.r2]
-- CHECK-NEXT:     implicit "**" [work.q.r2, std.standard.integer return work.q.r2]
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a;
  type a is array (0 to 1) of b;
end;
use work.p.all;
package q is
  subtype s is b;
  alias al is work.p.b;
  subtype t is al;
  type r1 is range 0 to s'length;
  type r2 is range 0 to t'length;
end;
