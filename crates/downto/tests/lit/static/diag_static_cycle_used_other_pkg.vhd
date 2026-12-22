-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- is used by name in another package, as a subtype and as an element.
-- The cycle is reported once (DT0306); what is defined through it is of
-- unknown class and reports nothing more (LRM 9.4).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   type b : subtype unknown
-- CHECK-NEXT:   42..48 0 to 1 : local
-- CHECK-NEXT:   42..43 0 : local
-- CHECK-NEXT:   47..48 1 : local
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   75..81 0 to 1 : local
-- CHECK-NEXT:   75..76 0 : local
-- CHECK-NEXT:   80..81 1 : local
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NEXT:   subtype s2 : subtype unknown
-- CHECK-NEXT:   type b2 : subtype unknown
-- CHECK-NEXT:   153..159 0 to 1 : local
-- CHECK-NEXT:   153..154 0 : local
-- CHECK-NEXT:   158..159 1 : local
-- CHECK-NEXT:   type r2 : subtype unknown
-- CHECK-NEXT:   193..207 0 to s2'length : unknown
-- CHECK-NEXT:   193..194 0 : local
-- CHECK-NEXT:   198..207 s2'length : unknown
-- CHECK-NEXT:   type r3 : subtype unknown
-- CHECK-NEXT:   228..242 0 to b2'length : unknown
-- CHECK-NEXT:   228..229 0 : local
-- CHECK-NEXT:   233..242 b2'length : unknown
-- CHECK-NEXT:   constant c : unknown subtype local
-- CHECK-NEXT:   270..285 work.p.a'length : unknown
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
