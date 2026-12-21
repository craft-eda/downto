-- One association of a record aggregate may give several elements only if
-- they have one type (LRM 9.3.3.2); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 100..112 (a | b => 1) : work.p.rec
-- CHECK-NEXT: 101..102 a : error
-- CHECK-NEXT: 110..111 1 : universal_integer
-- CHECK-NEXT: t.vhd:101..102: error[DT0319]: one association gives elements a, b of record type rec, which are not all of one type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    a : integer;
    b : bit;
  end record;
  constant r : rec := (a | b => 1);
end;
