-- Object and non-object aliases, with subtype indications and signatures.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant c : (subtype bit_vector (index (downto 7 0))) := b"00000000"
-- CHECK-NEXT: 1 alias hi : (subtype bit_vector (index (downto 3 0))) is (apply c (downto 7 4))
-- CHECK-NEXT: 2 alias lo is (apply c (downto 3 0))
-- CHECK-NEXT: 3 alias plus is "+" [integer, integer return integer]
-- CHECK-NEXT: 4 alias std_bit is std.standard.bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant c : bit_vector(7 downto 0) := x"00";
  alias hi : bit_vector(3 downto 0) is c(7 downto 4);
  alias lo is c(3 downto 0);
  alias plus is "+" [integer, integer return integer];
  alias std_bit is std.standard.bit;
end package;
