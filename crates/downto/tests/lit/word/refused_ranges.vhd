-- An index range that is not known: that of a slice with bounds that move, that of a
-- function of a package with no known result, and one that depends on a value. Only
-- what depends on it is refused (LRM 16.2.3): the length of the second result is known.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (loop) at t.vhd:{{[0-9.]+}}: the loop has a range that is not static
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the attribute length of an object without a static range is not lowered by this version of the stage
-- CHECK-NEXT: without item: n(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the attribute left of an object without a static range is not lowered by this version of the stage
-- CHECK-NEXT: without item: n(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign n(2) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 4
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the attribute length of an object without a static range is not lowered by this version of the stage
-- CHECK-NEXT: without item: n(3)
-- CHECK-NEXT: sources of q: process 0; unresolved
-- CHECK-NEXT: sources of n: item 0, process 1, process 2, process 4; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0708]: the driver of q(0) has no item: the loop has a range that is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of n(1) has no item: the attribute left of an object without a static range is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of n(0) has no item: the attribute length of an object without a static range is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of n(3) has no item: the attribute length of an object without a static range is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
package p is
  function any(d : std_ulogic_vector) return std_ulogic;
  function left(d : signed) return integer;
  function size(d : signed) return integer;
end package;
package body p is
  function any(d : std_ulogic_vector) return std_ulogic is
    variable v : std_ulogic := '0';
  begin
    for i in d'range loop
      v := v or d(i);
    end loop;
    return v;
  end function;
  function left(d : signed) return integer is
  begin
    return d'left;
  end function;
  function size(d : signed) return integer is
  begin
    return d'length;
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.fixed_pkg.all;
use work.p.all;
entity top is
  port (a : in std_ulogic_vector(7 downto 0); s : in signed(0 to 3); f : in ufixed(3 downto -2);
        i : in integer range 1 to 7; q : out std_ulogic_vector(0 to 1); n : out integer_vector(0 to 5));
end entity;
architecture rtl of top is
begin
  -- The bounds are those of a slice that moves.
  q(0) <= any(a(i downto i - 1));
  -- The body of the package is not looked at.
  n(0) <= "+"(f, f)'length;
  -- The argument itself where the distance is 0, and else 3 downto 0.
  n(1) <= left(shift_right(s, i - 1));
  n(2) <= size(shift_right(s, i - 1));
  -- The size is not known.
  n(3) <= to_unsigned(3, i)'length;
end architecture;
