-- A choice that names a parameter of its own list is reported as that alone, and
-- not also as a choice that is not static beside others (LRM 6.5.6.1, 9.3.3.3). In
-- the body the parameter is of an outer list, and the second rule applies.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:109..134: warning[DT0902]: the default expression of an interface object is not static, as a is a parameter: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:110..111: error[DT0225]: parameter a is named in a declaration of its own parameter list, which only a generic list allows (LRM 6.5.6.1)
-- CHECK-NEXT: t.vhd:212..213: error[DT0225]: parameter a is named in a declaration of its own parameter list, which only a generic list allows (LRM 6.5.6.1)
-- CHECK-NEXT: t.vhd:287..288: error[DT0319]: a choice that is not locally static, as the parameter a, is allowed only as the single choice of an array aggregate with one element association
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type t is array (integer range <>) of bit;
  procedure q (a : in integer; b : in t(0 to 1) := (a => '1', others => '0'));
end;
package body p is
  procedure q (a : in integer; b : in t(0 to 1) := (a => '1', others => '0')) is
    variable w : t(0 to 1);
  begin
    w := (a => '1', others => '0');
  end;
end;
