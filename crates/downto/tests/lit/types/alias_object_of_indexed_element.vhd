-- An alias of an indexed name has the element subtype.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.word : std.standard.bit_vector(15 downto 0)
-- CHECK-NEXT: alias work.p.msb : object std.standard.bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant word : bit_vector(15 downto 0) := (others => '0');
  alias msb is word(15);
end;
