-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- is the actual of a generic type, used through the instance.
-- The cycle is reported once (DT0306); what is defined through it is of
-- unknown class and reports nothing more (LRM 9.4).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gq package t.vhd
-- CHECK-NEXT:   subtype st : subtype unknown
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT:   type b : subtype unknown
-- CHECK-NEXT:   100..106 0 to 1 : local
-- CHECK-NEXT:   100..101 0 : local
-- CHECK-NEXT:   105..106 1 : local
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   133..139 0 to 1 : local
-- CHECK-NEXT:   133..134 0 : local
-- CHECK-NEXT:   138..139 1 : local
-- CHECK-NEXT:   type r : subtype unknown
-- CHECK-NEXT:   214..230 0 to i.st'length : unknown
-- CHECK-NEXT:   214..215 0 : local
-- CHECK-NEXT:   219..230 i.st'length : unknown
-- CHECK-NEXT:   subtype s : subtype unknown
-- CHECK-NEXT:   type r2 : subtype unknown
-- CHECK-NEXT:   272..285 0 to s'length : unknown
-- CHECK-NEXT:   272..273 0 : local
-- CHECK-NEXT:   277..285 s'length : unknown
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
