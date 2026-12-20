-- The null literal.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 type r incomplete
-- CHECK-NEXT: 1 type a access (subtype r)
-- CHECK-NEXT: 2 implicit a
-- CHECK-NEXT: 3 type r record
-- CHECK-NEXT: 0 field x : (subtype integer)
-- CHECK-NEXT: 4 implicit r
-- CHECK-NEXT: 5 constant n : (subtype a) := null
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  type r;
  type a is access r;
  type r is record x : integer; end record;
  constant n : a := null;
end package;
