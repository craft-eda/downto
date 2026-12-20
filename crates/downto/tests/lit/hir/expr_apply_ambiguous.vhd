-- Calls, indexing, slicing and conversions stay one ambiguous application.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := (apply f 1)
-- CHECK-NEXT: 1 constant b : (subtype integer) := (apply (apply m 1) 2)
-- CHECK-NEXT: 2 constant c : (subtype bit_vector) := (apply v (downto 3 0))
-- CHECK-NEXT: 3 constant d : (subtype integer) := (apply integer r)
-- CHECK-NEXT: 4 constant e : (subtype integer) := (apply f (=> x 1) (=> y open))
-- CHECK-NEXT: 5 constant g : (subtype integer) := f
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := f(1);
  constant b : integer := m(1)(2);
  constant c : bit_vector := v(3 downto 0);
  constant d : integer := integer(r);
  constant e : integer := f(x => 1, y => open);
  constant g : integer := f;
end package;
