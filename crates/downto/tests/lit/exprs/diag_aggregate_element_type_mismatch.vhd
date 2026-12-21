-- The value of a record element has the element's type (LRM 9.3.3.2);
-- both reference tools reject an integer for a BIT.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 100..116 (a => 1, b => 2) : work.p.rec
-- CHECK-NEXT: 106..107 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 114..115 2 : error
-- CHECK-NEXT: t.vhd:114..115: error[DT0302]: expression of type universal_integer where type bit is required
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    a : integer;
    b : bit;
  end record;
  constant r : rec := (a => 1, b => 2);
end;
