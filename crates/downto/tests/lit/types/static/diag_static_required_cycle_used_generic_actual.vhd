-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- is the actual of a generic type, used through the instance.
-- The cycle is reported once (DT0306); what is defined through it is of
-- unknown class and reports nothing more (LRM 9.4).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gq package t.vhd
-- CHECK-NEXT:   generic-type work.gq.t : generic type
-- CHECK-NEXT:     implicit "=" [work.gq.t, work.gq.t return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.gq.t, work.gq.t return std.standard.boolean]
-- CHECK-NEXT:   subtype work.gq.st : work.gq.t
-- CHECK-NEXT: work.p package t.vhd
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
-- CHECK-NEXT:   type work.p.r : integer range 0 to i.st'length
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
-- CHECK-NEXT:   subtype work.p.s : work.p.i.st (base work.p.a'base)
-- CHECK-NEXT:   type work.p.r2 : integer range 0 to s'length
-- CHECK-NEXT:     implicit "=" [work.p.r2, work.p.r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.p.r2, work.p.r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.p.r2, work.p.r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.p.r2, work.p.r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.p.r2, work.p.r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.p.r2, work.p.r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.p.r2, work.p.r2 return work.p.r2]
-- CHECK-NEXT:     implicit maximum [work.p.r2, work.p.r2 return work.p.r2]
-- CHECK-NEXT:     implicit to_string [work.p.r2 return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.p.r2, work.p.r2 return work.p.r2]
-- CHECK-NEXT:     implicit "-" [work.p.r2, work.p.r2 return work.p.r2]
-- CHECK-NEXT:     implicit "+" [work.p.r2 return work.p.r2]
-- CHECK-NEXT:     implicit "-" [work.p.r2 return work.p.r2]
-- CHECK-NEXT:     implicit "abs" [work.p.r2 return work.p.r2]
-- CHECK-NEXT:     implicit "*" [work.p.r2, work.p.r2 return work.p.r2]
-- CHECK-NEXT:     implicit "/" [work.p.r2, work.p.r2 return work.p.r2]
-- CHECK-NEXT:     implicit "mod" [work.p.r2, work.p.r2 return work.p.r2]
-- CHECK-NEXT:     implicit "rem" [work.p.r2, work.p.r2 return work.p.r2]
-- CHECK-NEXT:     implicit "**" [work.p.r2, std.standard.integer return work.p.r2]
-- CHECK-NEXT: t.vhd:111..112: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gq is
  generic (type t);
  subtype st is t;
end;
package p is
  type a;
  type b is array (0 to 1) of a;
  type a is array (0 to 1) of b;
  package i is new work.gq generic map (t => a);
  type r is range 0 to i.st'length;
  subtype s is i.st;
  type r2 is range 0 to s'length;
end;
