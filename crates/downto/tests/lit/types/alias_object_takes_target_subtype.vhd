-- An object alias without a subtype indication has the subtype of the
-- object it denotes (LRM 6.6.2).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.word : std.standard.bit_vector(15 downto 0)
-- CHECK-NEXT: alias work.p.whole : object std.standard.bit_vector(_)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant word : bit_vector(15 downto 0) := (others => '0');
  alias whole is word;
end;
