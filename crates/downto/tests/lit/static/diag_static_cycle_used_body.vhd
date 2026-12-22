-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- in a package is used in its package body.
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
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT:   subtype s1 : subtype unknown
-- CHECK-NEXT:   type r1 : subtype unknown
-- CHECK-NEXT:   150..164 0 to s1'length : unknown
-- CHECK-NEXT:   150..151 0 : local
-- CHECK-NEXT:   155..164 s1'length : unknown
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
