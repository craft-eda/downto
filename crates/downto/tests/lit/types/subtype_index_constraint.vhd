-- An index constraint on an unbounded array type (LRM 5.3.2.2).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.nibble : std.standard.bit_vector(3 downto 0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype nibble is bit_vector(3 downto 0);
end;
