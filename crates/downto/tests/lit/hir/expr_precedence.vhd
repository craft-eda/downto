-- Binary operators nest by VHDL precedence and associate to the left.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := (+ 1 (* 2 (** 3 2)))
-- CHECK-NEXT: 1 constant b : (subtype integer) := (- (- 1 2) 3)
-- CHECK-NEXT: 2 constant c : (subtype boolean) := (and (and x y) z)
-- CHECK-NEXT: 3 constant d : (subtype boolean) := (or (= x 1) (/= y 2))
-- CHECK-NEXT: 4 constant e : (subtype integer) := (- (* 2 3))
-- CHECK-NEXT: 5 constant f : (subtype integer) := (rem (mod (** 2 3) 5) 4)
-- CHECK-NEXT: 6 constant g : (subtype bit_vector) := (sll (& u v) 2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := 1 + 2 * 3 ** 2;
  constant b : integer := 1 - 2 - 3;
  constant c : boolean := x and y and z;
  constant d : boolean := x = 1 or y /= 2;
  constant e : integer := -2 * 3;
  constant f : integer := 2 ** 3 mod 5 rem 4;
  constant g : bit_vector := u & v sll 2;
end package;
