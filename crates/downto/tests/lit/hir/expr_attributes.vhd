-- Attribute names keep the prefix, an optional signature and the designator.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := v'length
-- CHECK-NEXT: 1 constant b : (subtype integer) := (apply v'high 2)
-- CHECK-NEXT: 2 constant c : (subtype string) := (apply integer'image 3)
-- CHECK-NEXT: 3 constant d : (subtype boolean) := f[integer return bit]'foo
-- CHECK-NEXT: 4 constant e : (subtype integer) := (apply s'delayed (phys 1 ns))'last_value
-- CHECK-NEXT: 5 constant f : (subtype integer) := t'subtype'left
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := v'length;
  constant b : integer := v'high(2);
  constant c : string := integer'image(3);
  constant d : boolean := f[integer return bit]'foo;
  constant e : integer := s'delayed(1 ns)'last_value;
  constant f : integer := t'subtype'left;
end package;
