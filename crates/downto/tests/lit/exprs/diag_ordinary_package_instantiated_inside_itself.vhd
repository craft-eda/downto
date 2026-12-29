-- A package that is not uninstantiated and is instantiated inside itself or in
-- its body has one error at the name (LRM 4.7, 4.9): that it is inside.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error[
-- CHECK: t.vhd:103..105: error[DT0218]: package gp is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: t.vhd:264..266: error[DT0218]: package pp is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NOT: error
-- FILE: t.vhd
package u is
  package gp is
    generic (k : integer);
    generic map (k => 1);
    package y is new gp generic map (k => 2);
  end package;
  package pp is
    procedure q;
  end package;
end package;
package body u is
  package body pp is
    package y is new pp;
    procedure q is begin end procedure;
  end package body;
end package body;
