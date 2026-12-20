-- An object alias with a subtype indication views the object through that
-- subtype, which must have the target's base type.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.word : std.standard.bit_vector(15 downto 0)
-- CHECK-NEXT: alias work.p.hi : object std.standard.bit_vector(7 downto 0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant word : bit_vector(15 downto 0) := (others => '0');
  alias hi : bit_vector(7 downto 0) is word(15 downto 8);
end;
