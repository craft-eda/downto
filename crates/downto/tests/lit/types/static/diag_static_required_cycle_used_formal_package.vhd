-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- in a generic package is used through a formal generic package of another.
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
-- CHECK-NEXT: work.r package t.vhd
-- CHECK-NEXT:   subtype work.r.s : work.r.pp.b
-- CHECK-NEXT:   type work.r.rr : integer range 0 to s'length
-- CHECK-NEXT:     implicit "=" [work.r.rr, work.r.rr return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.r.rr, work.r.rr return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.r.rr, work.r.rr return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.r.rr, work.r.rr return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.r.rr, work.r.rr return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.r.rr, work.r.rr return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.r.rr, work.r.rr return work.r.rr]
-- CHECK-NEXT:     implicit maximum [work.r.rr, work.r.rr return work.r.rr]
-- CHECK-NEXT:     implicit to_string [work.r.rr return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.r.rr, work.r.rr return work.r.rr]
-- CHECK-NEXT:     implicit "-" [work.r.rr, work.r.rr return work.r.rr]
-- CHECK-NEXT:     implicit "+" [work.r.rr return work.r.rr]
-- CHECK-NEXT:     implicit "-" [work.r.rr return work.r.rr]
-- CHECK-NEXT:     implicit "abs" [work.r.rr return work.r.rr]
-- CHECK-NEXT:     implicit "*" [work.r.rr, work.r.rr return work.r.rr]
-- CHECK-NEXT:     implicit "/" [work.r.rr, work.r.rr return work.r.rr]
-- CHECK-NEXT:     implicit "mod" [work.r.rr, work.r.rr return work.r.rr]
-- CHECK-NEXT:     implicit "rem" [work.r.rr, work.r.rr return work.r.rr]
-- CHECK-NEXT:     implicit "**" [work.r.rr, std.standard.integer return work.r.rr]
-- CHECK-NEXT: work.ri package instance t.vhd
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
package r is
  generic (package pp is new work.gp generic map (<>));
  subtype s is pp.b;
  type rr is range 0 to s'length;
end;
package ri is new work.r generic map (pp => work.ip);
