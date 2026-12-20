-- Component declarations with generic and port regions.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 component adder
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 constant w in : (subtype natural) := 8
-- CHECK-NEXT: 1 ports
-- CHECK-NEXT: 0 signal a in : (subtype bit_vector (index (downto (- w 1) 0)))
-- CHECK-NEXT: 1 signal b in : (subtype bit_vector (index (downto (- w 1) 0)))
-- CHECK-NEXT: 2 signal s out : (subtype bit_vector (index (downto (- w 1) 0)))
-- CHECK-NEXT: 1 component empty
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  component adder is
    generic (w : natural := 8);
    port (a, b : in bit_vector(w - 1 downto 0); s : out bit_vector(w - 1 downto 0));
  end component;
  component empty
  end component empty;
end package;
