-- An index constraint on an already constrained array subtype is not
-- allowed (LRM 5.3.2.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.byte : std.standard.bit_vector(7 downto 0)
-- CHECK-NEXT: subtype work.p.t : work.p.byte(3 downto 0) (base std.standard.bit_vector)
-- CHECK-NEXT: t.vhd:70..74: error[DT0309]: byte is already constrained and takes no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype byte is bit_vector(7 downto 0);
  subtype t is byte(3 downto 0);
end;
