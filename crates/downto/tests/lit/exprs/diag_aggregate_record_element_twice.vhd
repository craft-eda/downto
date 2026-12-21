-- A record aggregate gives one element by position and again by name (LRM
-- 9.3.3.1); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 100..121 (1, a => 2, b => '0') : work.p.rec
-- CHECK-NEXT: 101..102 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 104..105 a : error
-- CHECK-NEXT: 109..110 2 : universal_integer
-- CHECK-NEXT: 117..120 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: t.vhd:104..105: error[DT0319]: element a of record type rec is given more than once
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    a : integer;
    b : bit;
  end record;
  constant r : rec := (1, a => 2, b => '0');
end;
