-- An index or slice stands in an item only where the item tells the index range of its
-- prefix: in its subtype, or as the bounds of a slice. Where the index range depends on
-- a value, or the function of a package has no known one, the index is refused (LRM 8.4,
-- 8.5).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: an index into a value with an index range that is not known is not lowered by this version of the stage
-- CHECK-NEXT: without item: b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: an index into a value with an index range that is not known is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: an index into a value with an index range that is not known is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: an index into a value with an index range that is not known is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: an index into a value with an index range that is not known is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q(4) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.numeric_std.shift_right[ieee.numeric_std.unresolved_signed, std.standard.integer return ieee.numeric_std.unresolved_signed](t, i) as type 7(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign q(5) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.numeric_std.shift_right[ieee.numeric_std.unresolved_signed, std.standard.integer return ieee.numeric_std.unresolved_signed](t, i) as type 7(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign q(6) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a((i + 1) downto i)(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign r : type 12, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a((i + 1) downto i)(1 downto 0) as type 12
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign q(7) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](a, a) as type 23(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign q(8) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '0'
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 4, item 5, process 1, process 2, process 3, process 4; unresolved
-- CHECK-NEXT: sources of b: process 0; unresolved
-- CHECK-NEXT: sources of r: item 3; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(1) has no item: an index into a value with an index range that is not known is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of b has no item: an index into a value with an index range that is not known is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(0) has no item: an index into a value with an index range that is not known is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(3) has no item: an index into a value with an index range that is not known is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(2) has no item: an index into a value with an index range that is not known is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.fixed_pkg.all;
package p is
  function second(d : std_ulogic_vector) return std_ulogic;
  function second(d : bit_vector) return bit;
  function second(d : signed) return std_ulogic;
  function second(d : ufixed) return std_ulogic;
  function last_two(d : std_ulogic_vector) return std_ulogic_vector;
end package;
package body p is
  function second(d : std_ulogic_vector) return std_ulogic is
  begin
    return d(1);
  end function;
  function second(d : bit_vector) return bit is
  begin
    return d(1);
  end function;
  function second(d : signed) return std_ulogic is
  begin
    return d(1);
  end function;
  function second(d : ufixed) return std_ulogic is
  begin
    return d(1);
  end function;
  function last_two(d : std_ulogic_vector) return std_ulogic_vector is
  begin
    return d(1 downto 0);
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.fixed_pkg.all;
use work.p.all;
entity top is
  port (a : in std_ulogic_vector(3 downto 0); x : in bit_vector(3 downto 0); y : in bit_vector(0 to 3);
        s : in signed(0 to 3); t : in signed(3 downto 0); f : in ufixed(3 downto 0);
        i : in natural range 0 to 2; q : out std_ulogic_vector(0 to 8); b : out bit;
        r : out std_ulogic_vector(1 downto 0));
end entity;
architecture rtl of top is
begin
  -- The index range is that of the one or of the other operand (LRM 5.3.2.4).
  b <= second(minimum(x, y));
  -- It is that of the argument where the distance is 0, and else 3 downto 0.
  q(0) <= second(shift_right(s, i));
  q(1) <= second(std_ulogic_vector(shift_right(s, i)));
  q(2) <= shift_right(s, i)(1);
  -- The body of the package is not looked at.
  q(3) <= second(f + f);
  -- Here both are the same.
  q(4) <= second(shift_right(t, i));
  q(5) <= shift_right(t, i)(1);
  -- The bounds of the slice stand in the item.
  q(6) <= second(a(i + 1 downto i));
  r <= last_two(a(i + 1 downto i));
  -- The prefix has an index range of its own.
  q(7) <= "and"(a, a)(1);
  q(8) <= '0';
end architecture;
