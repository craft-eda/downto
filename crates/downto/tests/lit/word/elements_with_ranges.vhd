-- An element of a composite value whose subtype leaves the index range open has the
-- one of its value (LRM 5.3.2.2). Where all values that a function returns have the
-- same one there, it is known like that of an array. Where the subtype of the result
-- or of a variable has one, the value is converted to it (LRM 10.13, 10.6.2.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 34 : type 7 = (select (c = '1'): (a, c), else (.0 => a, .1 => c)).d as type 7
-- CHECK: expr 104 : type 7 = (b, c) as type 11.d
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign y(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (select (c = '1'): (a, c), else (.0 => (a and b), .1 => c)).d as type 7(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign y(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (select (c = '1'): (a, c), else (.0 => a, .1 => c)).d as type 7(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign y(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (((('0' or expr 34(3)) or expr 34(2)) or expr 34(1)) or expr 34(0))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign n : type 6, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 4
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign y(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (select (c = '1'): (a, c), else (b, c)).d(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign w : type 8, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (c = '1'): (a, c), else (b, c)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: assign y(4) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (b, '1').d(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign y(5) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b as type 7(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: assign y(6) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (select (c = '1'): (b, '1'), else (a, '0')).d(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: assign v : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (.0 => b as type 7 with (i) => '1', .1 => (a, c).c).d
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 10, 11
-- CHECK-NEXT: item 10: assign y(7) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 104(0)
-- CHECK-NEXT: item 11: assign t : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 104
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 12
-- CHECK-NEXT: item 12: assign y(8) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '0'
-- CHECK-NEXT: sources of y: item 0, item 1, item 2, item 4, item 6, item 7, item 8, item 10, item 12; unresolved
-- CHECK-NEXT: sources of n: item 3; unresolved
-- CHECK-NEXT: sources of w: item 5; unresolved
-- CHECK-NEXT: sources of v: item 9; unresolved
-- CHECK-NEXT: sources of t: item 11; unresolved
-- FILE: t.vhd
package p is
  subtype down is bit_vector(3 downto 0);
  subtype up is bit_vector(0 to 3);
  type open_pair is record
    d : bit_vector;
    c : bit;
  end record;
  subtype pair is open_pair(d(3 downto 0));
  function same(c : bit; a, b : down) return open_pair;
  function fixed(c : bit; a : down; b : up) return pair;
  function low(r : open_pair) return bit;
  function size(r : open_pair) return integer;
  function any(r : open_pair) return bit;
  function kept(a : down; b : up) return bit;
  function kept_part(a : down; b : up) return bit;
  function chosen(c : bit; a : down; b : up) return bit;
  procedure put(variable r : inout open_pair; d : in bit_vector; i : in natural);
  procedure change(variable r : inout open_pair; x : in open_pair; q : out bit);
end package;
package body p is
  function same(c : bit; a, b : down) return open_pair is
  begin
    if c = '1' then return (a, c); end if;
    return (d => b, c => c);
  end function;
  function fixed(c : bit; a : down; b : up) return pair is
  begin
    if c = '1' then return (a, c); end if;
    return (b, c);
  end function;
  function low(r : open_pair) return bit is
  begin
    return r.d(0);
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
  function kept(a : down; b : up) return bit is
    variable r : pair := (a, '0');
  begin
    r := (b, '1');
    return r.d(0);
  end function;
  function kept_part(a : down; b : up) return bit is
    variable r : pair := (a, '0');
  begin
    r.d := b;
    return r.d(0);
  end function;
  function chosen(c : bit; a : down; b : up) return bit is
    variable r : pair := (a, '0');
  begin
    if c = '1' then
      r := (b, '1');
    end if;
    return r.d(0);
  end function;
  procedure put(variable r : inout open_pair; d : in bit_vector; i : in natural) is
  begin
    r.d := d;
    r.d(i) := '1';
  end procedure;
  procedure change(variable r : inout open_pair; x : in open_pair; q : out bit) is
  begin
    r := x;
    q := r.d(0);
  end procedure;
end package body;
use work.p.all;
entity top is
  port (a : in down; b : in up; c : in bit; i : in natural range 0 to 3;
        y : out bit_vector(0 to 8); n : out integer; w : out pair; v, t : out down);
end entity;
architecture rtl of top is
begin
  y(0) <= low(same(c, a, a and b));
  y(1) <= same(c, a, a).d(0);
  y(2) <= any(same(c, a, a));
  n <= size(same(c, a, a));
  -- The subtype of the result has the index range.
  y(3) <= low(fixed(c, a, b));
  w <= fixed(c, a, b);
  -- A variable keeps its index range (LRM 10.6.2.1).
  y(4) <= kept(a, b);
  y(5) <= kept_part(a, b);
  y(6) <= chosen(c, a, b);
  process (all)
    variable k : pair;
  begin
    k := (a, c);
    put(k, b, i);
    v <= k.d;
  end process;
  process (all)
    variable k : pair := (a, c);
    variable l : bit;
  begin
    change(k, (b, c), l);
    t <= k.d;
    y(7) <= l;
  end process;
  y(8) <= '0';
end architecture;
