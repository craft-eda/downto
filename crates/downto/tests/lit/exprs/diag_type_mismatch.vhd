-- A BOOLEAN value where an INTEGER is required (LRM 12.5); both reference
-- tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..43 true : error
-- CHECK-NEXT: t.vhd:39..43: error[DT0302]: expression of type boolean where type integer is required
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : integer := true;
end;
