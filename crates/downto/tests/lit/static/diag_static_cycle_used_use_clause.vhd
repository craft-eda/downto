-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- is made visible in another package by a use clause, or named there through an alias.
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
-- CHECK-NEXT:   subtype s : subtype unknown
-- CHECK-NEXT:   subtype t : subtype unknown
-- CHECK-NEXT:   type r1 : subtype unknown
-- CHECK-NEXT:   203..216 0 to s'length : unknown
-- CHECK-NEXT:   203..204 0 : local
-- CHECK-NEXT:   208..216 s'length : unknown
-- CHECK-NEXT:   type r2 : subtype unknown
-- CHECK-NEXT:   237..250 0 to t'length : unknown
-- CHECK-NEXT:   237..238 0 : local
-- CHECK-NEXT:   242..250 t'length : unknown
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a;
  type a is array (0 to 1) of b;
end;
use work.p.all;
package q is
  subtype s is b;
  alias al is work.p.b;
  subtype t is al;
  type r1 is range 0 to s'length;
  type r2 is range 0 to t'length;
end;
