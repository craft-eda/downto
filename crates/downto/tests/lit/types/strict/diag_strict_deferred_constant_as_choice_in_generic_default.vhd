-- Under --strict, a deferred constant named as a choice of an array
-- aggregate in the default of a formal generic, before its full declaration,
-- is the deviation DT0915 (LRM 4.8). Typing resolves such a choice.
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:114..115: error[DT0915]: deferred constant b is named in the default of a formal generic before its full declaration; LRM 4.8 admits there only the defaults of component generics and ports and of subprogram parameters
-- CHECK-NEXT: t.vhd:24..25: note: deferred here
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  constant b : integer;
  type arr is array (1 to 1) of bit;
  package n is
    generic (g : arr := (b => '1'));
  end package n;
end package;
package body p is
  constant b : integer := 1;
end package body;
