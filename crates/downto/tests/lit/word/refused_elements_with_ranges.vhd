-- A composite value that a function returns is refused where an element of it has one
-- of several index ranges, whatever looks at it. So is an aggregate or concatenation
-- that has a result with several index ranges as an element (LRM 5.3.2.2, 9.2.5,
-- 9.3.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a composite value with elements of different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a composite value with elements of different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a composite value with elements of different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a composite value with elements of different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a composite value with elements of different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a composite value with elements of different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a composite value with elements of different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: n
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a composite value with elements of different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: q
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a composite value with elements of different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(6)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(7)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(8)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(9)
-- CHECK-NEXT: sources of y: process 0, process 1, process 2, process 3, process 4, process 5, process 8, process 9, process 10, process 11; unresolved
-- CHECK-NEXT: sources of n: process 6; unresolved
-- CHECK-NEXT: sources of q: process 7; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y(8) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y(7) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y(9) has no item: a function that returns values with different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y(0) has no item: a composite value with elements of different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y(1) has no item: a composite value with elements of different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y(2) has no item: a composite value with elements of different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y(3) has no item: a composite value with elements of different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y(4) has no item: a composite value with elements of different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y(5) has no item: a composite value with elements of different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of n has no item: a composite value with elements of different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q has no item: a composite value with elements of different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y(6) has no item: a composite value with elements of different index ranges is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
package p is
  subtype down is bit_vector(3 downto 0);
  subtype up is bit_vector(0 to 3);
  type open_pair is record
    d : bit_vector;
    c : bit;
  end record;
  type nest is record
    p : open_pair;
    c : bit;
  end record;
  type words is array (natural range <>) of bit_vector;
  function pick_vector(c : bit; a : down; b : up) return bit_vector;
  function pick_pair(c : bit; a : down; b : up) return open_pair;
  function pick_words(c : bit; a : down; b : up) return words;
  function pick_nest(c : bit; a : down; b : up) return nest;
  function wide(c : bit; a : down) return open_pair;
  function low(r : open_pair) return bit;
  function low(r : words) return bit;
  function size(r : open_pair) return integer;
  function any(r : open_pair) return bit;
end package;
package body p is
  function pick_vector(c : bit; a : down; b : up) return bit_vector is
  begin
    if c = '1' then return a; end if;
    return b;
  end function;
  function pick_pair(c : bit; a : down; b : up) return open_pair is
  begin
    if c = '1' then return (a, c); end if;
    return (b, c);
  end function;
  function pick_words(c : bit; a : down; b : up) return words is
  begin
    if c = '1' then return (a, a); end if;
    return (b, b);
  end function;
  function pick_nest(c : bit; a : down; b : up) return nest is
  begin
    if c = '1' then return ((a, c), c); end if;
    return ((b, c), c);
  end function;
  function wide(c : bit; a : down) return open_pair is
  begin
    if c = '1' then return (a, c); end if;
    return (a & c, c);
  end function;
  function low(r : open_pair) return bit is
  begin
    return r.d(0);
  end function;
  function low(r : words) return bit is
  begin
    return r(0)(0);
  end function;
  function size(r : open_pair) return integer is
  begin
    return r.d'length;
  end function;
  function any(r : open_pair) return bit is
    variable v : bit;
  begin
    for i in r.d'range loop
      v := v or r.d(i);
    end loop;
    return v;
  end function;
end package body;
use work.p.all;
entity top is
  port (a : in down; b : in up; c : in bit; y : out bit_vector(0 to 9); n : out integer; q : out down);
end entity;
architecture rtl of top is
begin
  -- The element has the index range 3 downto 0 or 0 to 3.
  y(0) <= pick_pair(c, a, b).d(0);
  y(1) <= low(pick_pair(c, a, b));
  y(2) <= low(pick_words(c, a, b));
  y(3) <= pick_words(c, a, b)(1)(0);
  y(4) <= pick_nest(c, a, b).p.d(0);
  y(5) <= any(pick_pair(c, a, b));
  n <= size(pick_pair(c, a, b));
  q <= pick_pair(c, a, b).d;
  -- It has another length.
  y(6) <= low(wide(c, a));
  -- The element of an aggregate and of a concatenation is the whole result.
  y(7) <= low(pick_vector(c, a, b) & a);
  y(8) <= low(open_pair'(pick_vector(c, a, b), c));
  y(9) <= low(words'(pick_vector(c, a, b), pick_vector(c, a, b)));
end architecture;
