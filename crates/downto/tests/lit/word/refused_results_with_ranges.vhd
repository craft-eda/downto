-- The index range of a result that differs from path to path is not static. What
-- observes it is refused: an index, a slice, an attribute (LRM 16.2.3), a loop, a
-- parameter, a constant (LRM 5.3.2.2), an alias (LRM 6.6.2), an element of a composite
-- value, and values of different lengths.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(1 to 2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: n(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: f
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(6)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: n(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: n(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(7)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(8)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(9)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different lengths is not lowered by this version of the stage
-- CHECK-NEXT: without item: v
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns a value with an index range that is not known is not lowered by this version of the stage
-- CHECK-NEXT: without item: w
-- CHECK-NEXT: sources of q: process 0, process 1, process 3, process 4, process 6, process 7, process 10, process 11, process 12; unresolved
-- CHECK-NEXT: sources of n: process 2, process 8, process 9; unresolved
-- CHECK-NEXT: sources of f: process 5; unresolved
-- CHECK-NEXT: sources of v: process 13; unresolved
-- CHECK-NEXT: sources of w: process 14; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(3) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(4) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(7) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of f has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(5) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(6) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(8) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(9) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(0) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(1 to 2) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of n(0) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of n(1) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of n(2) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of v has no item: a function that returns values with different lengths is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of w has no item: a function that returns a value with an index range that is not known is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
package p is
  function pick(c : std_ulogic; d : std_ulogic_vector(3 downto 0)) return std_ulogic_vector;
  function short(c : std_ulogic; d : std_ulogic_vector(3 downto 0)) return std_ulogic_vector;
  function wide(c : std_ulogic; i : natural; d : std_ulogic_vector(3 downto 0)) return std_ulogic_vector;
  function any(d : std_ulogic_vector) return std_ulogic;
  function first(d : std_ulogic_vector) return std_ulogic;
  function named(d : std_ulogic_vector) return boolean;
  function kept(c : std_ulogic; d : std_ulogic_vector(3 downto 0)) return std_ulogic;
  function seen(d : std_ulogic_vector) return std_ulogic;
  type pair is record
    d : std_ulogic_vector;
    c : std_ulogic;
  end record;
  type words is array (natural range <>) of std_ulogic_vector;
  function low(r : pair) return std_ulogic;
  function low(r : words) return std_ulogic;
end package;
package body p is
  function pick(c : std_ulogic; d : std_ulogic_vector(3 downto 0)) return std_ulogic_vector is
  begin
    if c = '1' then
      return d;
    end if;
    return 4x"5";
  end function;
  function short(c : std_ulogic; d : std_ulogic_vector(3 downto 0)) return std_ulogic_vector is
  begin
    if c = '1' then
      return d;
    end if;
    return "01";
  end function;
  function wide(c : std_ulogic; i : natural; d : std_ulogic_vector(3 downto 0)) return std_ulogic_vector is
  begin
    if c = '1' then
      return d;
    end if;
    return std_ulogic_vector(to_unsigned(1, i));
  end function;
  function any(d : std_ulogic_vector) return std_ulogic is
    variable v : std_ulogic := '0';
  begin
    for i in d'range loop
      v := v or d(i);
    end loop;
    return v;
  end function;
  function first(d : std_ulogic_vector) return std_ulogic is
  begin
    return d(0);
  end function;
  function named(d : std_ulogic_vector) return boolean is
  begin
    return d = (d'range => '0');
  end function;
  function kept(c : std_ulogic; d : std_ulogic_vector(3 downto 0)) return std_ulogic is
    constant k : std_ulogic_vector := pick(c, d);
  begin
    return k(0);
  end function;
  -- An alias without a subtype indication has the index range of its object (LRM 6.6.2).
  function seen(d : std_ulogic_vector) return std_ulogic is
    alias e is d;
  begin
    return e(0);
  end function;
  function low(r : pair) return std_ulogic is
  begin
    return r.d(0);
  end function;
  function low(r : words) return std_ulogic is
  begin
    return r(0)(0);
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.p.all;
entity top is
  port (a : in std_ulogic_vector(3 downto 0); c : in std_ulogic; i : in natural range 0 to 7;
        q : out std_ulogic_vector(0 to 9); n : out integer_vector(0 to 2); f : out boolean;
        v : out std_ulogic_vector(3 downto 0); w : out std_ulogic_vector(1 downto 0));
end entity;
architecture rtl of top is
begin
  q(0) <= pick(c, a)(0);
  q(1 to 2) <= pick(c, a)(1 downto 0);
  n(0) <= pick(c, a)'left;
  q(3) <= any(pick(c, a));
  q(4) <= first(pick(c, a));
  f <= named(pick(c, a));
  q(5) <= kept(c, a);
  q(6) <= seen(pick(c, a));
  -- The index value of the element that is found.
  n(1) <= find_leftmost(unsigned(pick(c, a)), '1');
  n(2) <= a(pick(c, a)'range)'length;
  -- The operators keep the index range.
  q(7) <= first(std_ulogic_vector(unsigned(pick(c, a))));
  -- An element without a static index range has that of its value (LRM 5.3.2.2).
  q(8) <= low(pair'(pick(c, a), c));
  q(9) <= low(words'(pick(c, a), a));
  -- Other lengths.
  v <= short(c, a);
  w <= wide(c, i, a)(1 downto 0);
end architecture;
