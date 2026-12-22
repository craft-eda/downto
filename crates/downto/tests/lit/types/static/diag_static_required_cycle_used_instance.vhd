-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- in a generic package is used through an instance of it in another package.
-- The cycle is reported once (DT0306); what is defined through it is of
-- unknown class and reports nothing more (LRM 9.4).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT:   generic work.gp.n : std.standard.natural (base std.standard.integer)
-- CHECK-NEXT:   type work.gp.a : incomplete
-- CHECK-NEXT:   type work.gp.b : array (0 to n : std.standard.integer) of work.gp.a
-- CHECK-NEXT:     implicit "=" [work.gp.b, work.gp.b return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.gp.b, work.gp.b return std.standard.boolean]
-- CHECK-NEXT:     implicit "&" [work.gp.b, work.gp.b return work.gp.b]
-- CHECK-NEXT:     implicit "&" [work.gp.b, work.gp.a return work.gp.b]
-- CHECK-NEXT:     implicit "&" [work.gp.a, work.gp.b return work.gp.b]
-- CHECK-NEXT:     implicit "&" [work.gp.a, work.gp.a return work.gp.b]
-- CHECK-NEXT:   type work.gp.a : array (0 to 1 : std.standard.integer) of work.gp.b
-- CHECK-NEXT:     implicit "=" [work.gp.a, work.gp.a return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.gp.a, work.gp.a return std.standard.boolean]
-- CHECK-NEXT:     implicit "&" [work.gp.a, work.gp.a return work.gp.a]
-- CHECK-NEXT:     implicit "&" [work.gp.a, work.gp.b return work.gp.a]
-- CHECK-NEXT:     implicit "&" [work.gp.b, work.gp.a return work.gp.a]
-- CHECK-NEXT:     implicit "&" [work.gp.b, work.gp.b return work.gp.a]
-- CHECK-NEXT: work.ip package instance t.vhd
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NEXT:   subtype work.q.s3 : work.ip.b
-- CHECK-NEXT:   type work.q.r3 : integer range 0 to s3'length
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
-- CHECK-NEXT: t.vhd:84..85: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (n : natural := 1);
  type a;
  type b is array (0 to n) of a;
  type a is array (0 to 1) of b;
end;
package ip is new work.gp;
package q is
  subtype s3 is work.ip.b;
  type r3 is range 0 to s3'length;
end;
