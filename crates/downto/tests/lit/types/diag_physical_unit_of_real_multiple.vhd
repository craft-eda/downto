-- The multiple of a secondary unit is an integer literal, so 1.5 is not one,
-- nor is 2.0 (LRM 5.2.4.1). A based or an exponent form of an integer is.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:72..77: error[DT0314]: secondary unit v must be an integer multiple of a unit, so its literal takes no point (LRM 5.2.4.1)
-- CHECK-NEXT: t.vhd:89..94: error[DT0314]: secondary unit w must be an integer multiple of a unit, so its literal takes no point (LRM 5.2.4.1)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type t is range 0 to 100000
    units
      u;
      v = 1.5 u;
      w = 2.0 u;
      x = 1e2 u;
      y = 16#A# x;
      z = u;
    end units;
end;
