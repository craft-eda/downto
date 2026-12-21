-- A record aggregate with more positional values than the record has
-- elements (LRM 9.3.3.1); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 100..113 (1, '0', '1') : work.p.rec
-- CHECK-NEXT: 101..102 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 104..107 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 109..112 '1' : error
-- CHECK-NEXT: t.vhd:109..112: error[DT0319]: record type rec has 2 elements, and the aggregate gives more
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    a : integer;
    b : bit;
  end record;
  constant r : rec := (1, '0', '1');
end;
