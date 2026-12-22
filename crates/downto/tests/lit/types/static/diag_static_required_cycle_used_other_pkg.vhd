-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- is used by name in another package, as a subtype and as an element.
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
-- CHECK-NEXT:   subtype work.q.s2 : work.p.b
-- CHECK-NEXT:   type work.q.b2 : array (0 to 1 : std.standard.integer) of work.p.a
-- CHECK-NEXT:     implicit "=" [work.q.b2, work.q.b2 return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.q.b2, work.q.b2 return std.standard.boolean]
-- CHECK-NEXT:     implicit "&" [work.q.b2, work.q.b2 return work.q.b2]
-- CHECK-NEXT:     implicit "&" [work.q.b2, work.p.a return work.q.b2]
-- CHECK-NEXT:     implicit "&" [work.p.a, work.q.b2 return work.q.b2]
-- CHECK-NEXT:     implicit "&" [work.p.a, work.p.a return work.q.b2]
-- CHECK-NEXT:   type work.q.r2 : integer range 0 to s2'length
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
-- CHECK-NEXT:   type work.q.r3 : integer range 0 to b2'length
-- CHECK-NEXT:     implicit "=" [work.q.r3, work.q.r3 return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.q.r3, work.q.r3 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.q.r3, work.q.r3 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.q.r3, work.q.r3 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.q.r3, work.q.r3 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.q.r3, work.q.r3 return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.q.r3, work.q.r3 return work.q.r3]
-- CHECK-NEXT:     implicit maximum [work.q.r3, work.q.r3 return work.q.r3]
-- CHECK-NEXT:     implicit to_string [work.q.r3 return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.q.r3, work.q.r3 return work.q.r3]
-- CHECK-NEXT:     implicit "-" [work.q.r3, work.q.r3 return work.q.r3]
-- CHECK-NEXT:     implicit "+" [work.q.r3 return work.q.r3]
-- CHECK-NEXT:     implicit "-" [work.q.r3 return work.q.r3]
-- CHECK-NEXT:     implicit "abs" [work.q.r3 return work.q.r3]
-- CHECK-NEXT:     implicit "*" [work.q.r3, work.q.r3 return work.q.r3]
-- CHECK-NEXT:     implicit "/" [work.q.r3, work.q.r3 return work.q.r3]
-- CHECK-NEXT:     implicit "mod" [work.q.r3, work.q.r3 return work.q.r3]
-- CHECK-NEXT:     implicit "rem" [work.q.r3, work.q.r3 return work.q.r3]
-- CHECK-NEXT:     implicit "**" [work.q.r3, std.standard.integer return work.q.r3]
-- CHECK-NEXT:   constant work.q.c : std.standard.natural (base std.standard.integer)
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a;
  type a is array (0 to 1) of b;
end;
package q is
  subtype s2 is work.p.b;
  type b2 is array (0 to 1) of work.p.a;
  type r2 is range 0 to s2'length;
  type r3 is range 0 to b2'length;
  constant c : natural := work.p.a'length;
end;
