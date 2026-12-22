-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- in a package is used in its package body.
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
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT:   subtype work.p(body).s1 : work.p.b
-- CHECK-NEXT:   type work.p(body).r1 : integer range 0 to s1'length
-- CHECK-NEXT:     implicit "=" [work.p(body).r1, work.p(body).r1 return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.p(body).r1, work.p(body).r1 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.p(body).r1, work.p(body).r1 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.p(body).r1, work.p(body).r1 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.p(body).r1, work.p(body).r1 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.p(body).r1, work.p(body).r1 return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.p(body).r1, work.p(body).r1 return work.p(body).r1]
-- CHECK-NEXT:     implicit maximum [work.p(body).r1, work.p(body).r1 return work.p(body).r1]
-- CHECK-NEXT:     implicit to_string [work.p(body).r1 return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.p(body).r1, work.p(body).r1 return work.p(body).r1]
-- CHECK-NEXT:     implicit "-" [work.p(body).r1, work.p(body).r1 return work.p(body).r1]
-- CHECK-NEXT:     implicit "+" [work.p(body).r1 return work.p(body).r1]
-- CHECK-NEXT:     implicit "-" [work.p(body).r1 return work.p(body).r1]
-- CHECK-NEXT:     implicit "abs" [work.p(body).r1 return work.p(body).r1]
-- CHECK-NEXT:     implicit "*" [work.p(body).r1, work.p(body).r1 return work.p(body).r1]
-- CHECK-NEXT:     implicit "/" [work.p(body).r1, work.p(body).r1 return work.p(body).r1]
-- CHECK-NEXT:     implicit "mod" [work.p(body).r1, work.p(body).r1 return work.p(body).r1]
-- CHECK-NEXT:     implicit "rem" [work.p(body).r1, work.p(body).r1 return work.p(body).r1]
-- CHECK-NEXT:     implicit "**" [work.p(body).r1, std.standard.integer return work.p(body).r1]
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a;
  type a is array (0 to 1) of b;
end;
package body p is
  subtype s1 is b;
  type r1 is range 0 to s1'length;
end;
