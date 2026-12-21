-- A record aggregate gives no value for an element; each element is given
-- once and only once (LRM 9.3.3.1). Both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 113..131 (a => 1, b => '0') : error
-- CHECK-NEXT: 119..120 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 127..130 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: t.vhd:113..131: error[DT0319]: the aggregate of record type rec gives no value for element c
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    a : integer;
    b : bit;
    c : bit;
  end record;
  constant r : rec := (a => 1, b => '0');
end;
