-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- in a generic package is used through an instance declared in an architecture.
-- The cycle is reported once (DT0306); what is defined through it is of
-- unknown class and reports nothing more (LRM 9.4).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(rtl) architecture t.vhd
-- CHECK-NEXT:   subtype s : subtype unknown
-- CHECK-NEXT:   type r : subtype unknown
-- CHECK-NEXT:   235..248 0 to s'length : unknown
-- CHECK-NEXT:   235..236 0 : local
-- CHECK-NEXT:   240..248 s'length : unknown
-- CHECK-NEXT: work.gp package t.vhd
-- CHECK-NEXT:   generic n : global subtype local
-- CHECK-NEXT:   40..41 1 : local
-- CHECK-NEXT:   type b : subtype unknown
-- CHECK-NEXT:   73..79 0 to n : global
-- CHECK-NEXT:   73..74 0 : local
-- CHECK-NEXT:   78..79 n : global
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   106..112 0 to 1 : local
-- CHECK-NEXT:   106..107 0 : local
-- CHECK-NEXT:   111..112 1 : local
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
