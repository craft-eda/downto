-- Others in a record aggregate must stand for at least one element (LRM
-- 9.3.3.2); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 100..133 (a => 1, b => '0', others => '1') : error
-- CHECK-NEXT: 106..107 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 114..117 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 129..132 '1' : deferred (context)
-- CHECK-NEXT: t.vhd:100..133: error[DT0319]: others stands for no element of record type rec
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    a : integer;
    b : bit;
  end record;
  constant r : rec := (a => 1, b => '0', others => '1');
end;
