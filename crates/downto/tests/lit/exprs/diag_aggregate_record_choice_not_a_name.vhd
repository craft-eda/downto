-- A choice of a record aggregate is an element name or others (LRM
-- 9.3.3.1); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 104..120 (0 => 1, b => 2) : work.p.rec
-- CHECK-NEXT: 105..106 0 : error
-- CHECK-NEXT: 110..111 1 : universal_integer
-- CHECK-NEXT: 118..119 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:105..106: error[DT0319]: a choice of a record aggregate must be an element name or others
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    a : integer;
    b : integer;
  end record;
  constant r : rec := (0 => 1, b => 2);
end;
