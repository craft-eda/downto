-- 'HIGH needs a scalar type or an array prefix (LRM 16.2.2, 16.2.3);
-- both reference tools reject a record type.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 89..95 r'high : error
-- CHECK-NEXT: t.vhd:89..95: error[DT0330]: attribute 'high needs an array prefix, not record type r
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type r is record
    a : integer;
  end record;
  constant c : integer := r'high;
end;
