-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- in a generic package is used through an instance declared in an architecture.
-- The cycle is reported once (DT0306); what is defined through it is of
-- unknown class and reports nothing more (LRM 9.4).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(rtl) architecture t.vhd
-- CHECK-NEXT:   subtype work.e(rtl).s : work.e(rtl).li.b
-- CHECK-NEXT:   type work.e(rtl).r : integer range 0 to s'length
-- CHECK-NEXT:     implicit "=" [work.e(rtl).r, work.e(rtl).r return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.e(rtl).r, work.e(rtl).r return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.e(rtl).r, work.e(rtl).r return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.e(rtl).r, work.e(rtl).r return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.e(rtl).r, work.e(rtl).r return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.e(rtl).r, work.e(rtl).r return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.e(rtl).r, work.e(rtl).r return work.e(rtl).r]
-- CHECK-NEXT:     implicit maximum [work.e(rtl).r, work.e(rtl).r return work.e(rtl).r]
-- CHECK-NEXT:     implicit to_string [work.e(rtl).r return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.e(rtl).r, work.e(rtl).r return work.e(rtl).r]
-- CHECK-NEXT:     implicit "-" [work.e(rtl).r, work.e(rtl).r return work.e(rtl).r]
-- CHECK-NEXT:     implicit "+" [work.e(rtl).r return work.e(rtl).r]
-- CHECK-NEXT:     implicit "-" [work.e(rtl).r return work.e(rtl).r]
-- CHECK-NEXT:     implicit "abs" [work.e(rtl).r return work.e(rtl).r]
-- CHECK-NEXT:     implicit "*" [work.e(rtl).r, work.e(rtl).r return work.e(rtl).r]
-- CHECK-NEXT:     implicit "/" [work.e(rtl).r, work.e(rtl).r return work.e(rtl).r]
-- CHECK-NEXT:     implicit "mod" [work.e(rtl).r, work.e(rtl).r return work.e(rtl).r]
-- CHECK-NEXT:     implicit "rem" [work.e(rtl).r, work.e(rtl).r return work.e(rtl).r]
-- CHECK-NEXT:     implicit "**" [work.e(rtl).r, std.standard.integer return work.e(rtl).r]
-- CHECK-NEXT: work.gp package t.vhd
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
-- CHECK-NEXT: t.vhd:84..85: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (n : natural := 1);
  type a;
  type b is array (0 to n) of a;
  type a is array (0 to 1) of b;
end;
entity e is end;
architecture rtl of e is
  package li is new work.gp;
  subtype s is li.b;
  type r is range 0 to s'length;
begin
end;
