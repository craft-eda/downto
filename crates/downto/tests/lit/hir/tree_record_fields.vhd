-- Record fields form a region of their own, one entry per identifier.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 type rec record
-- CHECK-NEXT: 0 field a : (subtype integer)
-- CHECK-NEXT: 1 field b : (subtype integer)
-- CHECK-NEXT: 2 field c : (subtype bit_vector (index (downto 7 0)))
-- CHECK-NEXT: 1 implicit rec
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  type rec is record
    a, b : integer;
    c : bit_vector(7 downto 0);
  end record;
end package;
