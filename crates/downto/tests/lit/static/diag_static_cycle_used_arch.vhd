-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- in an entity is used in its architecture.
-- The cycle is reported once (DT0306); what is defined through it is of
-- unknown class and reports nothing more (LRM 9.4).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT:   type eb : subtype unknown
-- CHECK-NEXT:   42..48 0 to 1 : local
-- CHECK-NEXT:   42..43 0 : local
-- CHECK-NEXT:   47..48 1 : local
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   75..81 0 to 1 : local
-- CHECK-NEXT:   75..76 0 : local
-- CHECK-NEXT:   80..81 1 : local
-- CHECK-NEXT: work.e(rtl) architecture t.vhd
-- CHECK-NEXT:   subtype s2 : subtype unknown
-- CHECK-NEXT:   type r2 : subtype unknown
-- CHECK-NEXT:   159..173 0 to s2'length : unknown
-- CHECK-NEXT:   159..160 0 : local
-- CHECK-NEXT:   164..173 s2'length : unknown
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  type a;
  type eb is array (0 to 1) of a;
  type a is array (0 to 1) of eb;
end;
architecture rtl of e is
  subtype s2 is eb;
  type r2 is range 0 to s2'length;
begin
end;
