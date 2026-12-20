-- An alias of a slice has the type of the sliced array; the bounds come
-- from the discrete range and are not evaluated.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.word : std.standard.bit_vector(15 downto 0)
-- CHECK-NEXT: alias work.p.lo : object std.standard.bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant word : bit_vector(15 downto 0) := (others => '0');
  alias lo is word(7 downto 0);
end;
