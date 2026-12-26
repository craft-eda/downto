-- A choice of an aggregate in a default is an expression too, so it does not
-- name a parameter of its own list (LRM 6.5.6.1). In the body the parameter may
-- be a choice.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:109..119: warning[DT0902]: the default expression of an interface object is not static, as a is a parameter: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:110..111: error[DT0225]: parameter a is named in a declaration of its own parameter list, which only a generic list allows (LRM 6.5.6.1)
-- CHECK-NEXT: t.vhd:197..198: error[DT0225]: parameter a is named in a declaration of its own parameter list, which only a generic list allows (LRM 6.5.6.1)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type t is array (integer range <>) of bit;
  procedure q (a : in integer; b : in t(0 to 1) := (a => '1'));
end;
package body p is
  procedure q (a : in integer; b : in t(0 to 1) := (a => '1')) is
    variable w : t(0 to 0);
  begin
    w := (a => '1');
  end;
end;
