-- A choice of a record aggregate that names no element of the record type
-- (LRM 9.3.3.2); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 100..118 (a => 1, c => '0') : work.p.rec
-- CHECK-NEXT: 106..107 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 109..110 c : error
-- CHECK-NEXT: 114..117 '0' : deferred (context)
-- CHECK-NEXT: t.vhd:109..110: error[DT0316]: record type rec has no element named c
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    a : integer;
    b : bit;
  end record;
  constant r : rec := (a => 1, c => '0');
end;
