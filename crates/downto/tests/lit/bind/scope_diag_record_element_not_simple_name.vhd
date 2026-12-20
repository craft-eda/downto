-- Record element names are declared in the record type's region (LRM 5.3.3,
-- 12.1) and are not directly visible as simple names outside it.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 40..47 integer -> std.standard.integer@type
-- CHECK-NEXT: 78..85 integer -> std.standard.integer@type
-- CHECK-NEXT: 89..90 f -> unresolved
-- CHECK-NEXT: e.vhd:89..90: error[DT0206]: f is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  type r is record
    f : integer;
  end record;
  constant c : integer := f;
end package;
