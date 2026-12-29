-- What a resolution function of the user gives is a table that the values of
-- the sources go through in any order. The first entry is for no source. A
-- function that reads its values in one loop has a table for any number of
-- them, and any other is tried for each number that the signal has (WS-10, LRM
-- 4.6, 14.7.3.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: sources of o: item 0; unresolved
-- CHECK: sources of s1: item 0, item 1, item 2; by work.p.low[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: 'Z', 'Z' to 0, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: '0', '0' '1' 'Z' to 1
-- CHECK-NEXT: 2: '1', '0' to 1, '1' 'Z' to 2
-- CHECK-NEXT: sources of s2: item 3, instance 0 connection 1; by work.p.low[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: 'Z', 'Z' to 0, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: '0', '0' '1' 'Z' to 1
-- CHECK-NEXT: 2: '1', '0' to 1, '1' 'Z' to 2
-- CHECK-NEXT: sources of s3: item 4, item 5; by work.p.count[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2, 'Z' to 3
-- CHECK-NEXT: 1: nothing, '0' to 4, '1' to 5, 'Z' to 6
-- CHECK-NEXT: 2: nothing, '0' to 5, '1' to 7, 'Z' to 8
-- CHECK-NEXT: 3: nothing, '0' to 6, '1' to 8, 'Z' to 9
-- CHECK-NEXT: 4: '0'
-- CHECK-NEXT: 5: '0'
-- CHECK-NEXT: 6: '0'
-- CHECK-NEXT: 7: '1'
-- CHECK-NEXT: 8: '0'
-- CHECK-NEXT: 9: '0'
-- CHECK-NEXT: sources of s4: item 6, item 7, item 8; by work.p.alone[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: '1', '0' to 1, '1' to 2, 'Z' to 3
-- CHECK-NEXT: 1: '0', '0' '1' 'Z' to 4
-- CHECK-NEXT: 2: '1', '0' 'Z' to 4, '1' to 5
-- CHECK-NEXT: 3: 'Z', '0' '1' 'Z' to 4
-- CHECK-NEXT: 4: '0', '0' '1' 'Z' to 4
-- CHECK-NEXT: 5: '1', '0' 'Z' to 4, '1' to 5
-- CHECK-NEXT: sources of s5: item 9, item 10; by work.p.join[work.p.pairs return work.p.pair]
-- CHECK-NEXT: 0: (a => '1', b => false), (a => '1', b => false) (a => 'Z', b => false) to 0, (a => '0', b => false) to 1, (a => '0', b => true) to 2, (a => '1', b => true) (a => 'Z', b => true) to 3
-- CHECK-NEXT: 1: (a => '0', b => false), (a => '0', b => false) (a => '1', b => false) (a => 'Z', b => false) to 1, (a => '0', b => true) (a => '1', b => true) (a => 'Z', b => true) to 2
-- CHECK-NEXT: 2: (a => '0', b => true), (a => '0', b => true) (a => '1', b => true) (a => 'Z', b => true) to 1, (a => '0', b => false) (a => '1', b => false) (a => 'Z', b => false) to 2
-- CHECK-NEXT: 3: (a => '1', b => true), (a => '1', b => true) (a => 'Z', b => true) to 0, (a => '0', b => true) to 1, (a => '0', b => false) to 2, (a => '1', b => false) (a => 'Z', b => false) to 3
-- CHECK-NEXT: sources of s6: item 11, item 12; by work.p.most[work.p.levels return std.standard.integer]
-- CHECK-NEXT: 0: 0, 0 to 0, 1 to 1, 2 to 2
-- CHECK-NEXT: 1: 1, 0 1 to 1, 2 to 2
-- CHECK-NEXT: 2: 2, 0 1 2 to 2
-- CHECK-NEXT: sources of s7: item 13, item 14; by work.p.twice[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2, 'Z' to 3
-- CHECK-NEXT: 1: nothing, '0' to 4, '1' to 5, 'Z' to 6
-- CHECK-NEXT: 2: nothing, '0' to 5, '1' to 7, 'Z' to 8
-- CHECK-NEXT: 3: nothing, '0' to 6, '1' to 8, 'Z' to 9
-- CHECK-NEXT: 4: '1'
-- CHECK-NEXT: 5: '1'
-- CHECK-NEXT: 6: '1'
-- CHECK-NEXT: 7: '1'
-- CHECK-NEXT: 8: '1'
-- CHECK-NEXT: 9: '0'
-- CHECK-NEXT: sources of s8: item 15, item 16; by work.p.couple[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2, 'Z' to 3
-- CHECK-NEXT: 1: nothing, '0' to 4, '1' to 5, 'Z' to 6
-- CHECK-NEXT: 2: nothing, '0' to 5, '1' to 7, 'Z' to 8
-- CHECK-NEXT: 3: nothing, '0' to 6, '1' to 8, 'Z' to 9
-- CHECK-NEXT: 4: '0'
-- CHECK-NEXT: 5: '0'
-- CHECK-NEXT: 6: '0'
-- CHECK-NEXT: 7: '0'
-- CHECK-NEXT: 8: '0'
-- CHECK-NEXT: 9: '0'
-- CHECK-NEXT: sources of v: item 17, item 18; elements by work.p.low[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: 'Z', 'Z' to 0, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: '0', '0' '1' 'Z' to 1
-- CHECK-NEXT: 2: '1', '0' to 1, '1' 'Z' to 2
-- CHECK-NEXT: sources of w: item 19, item 20; elements by work.p.ends[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2, 'Z' to 3
-- CHECK-NEXT: 1: nothing, '0' to 4, '1' to 5, 'Z' to 6
-- CHECK-NEXT: 2: nothing, '0' to 5, '1' to 7, 'Z' to 8
-- CHECK-NEXT: 3: nothing, '0' to 6, '1' to 8, 'Z' to 9
-- CHECK-NEXT: 4: '0'
-- CHECK-NEXT: 5: '0'
-- CHECK-NEXT: 6: '0'
-- CHECK-NEXT: 7: '1'
-- CHECK-NEXT: 8: '1'
-- CHECK-NEXT: 9: '1'
-- CHECK-NEXT: sources of one: item 21; by work.p.back[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: '1', 'Z' to 0, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: 'Z'
-- CHECK-NEXT: 2: 'Z'
-- CHECK-NEXT: sources of x1: block 1 connection 0, block 1 connection 1; by work.p.couple[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2, 'Z' to 3
-- CHECK-NEXT: 1: nothing, '0' to 4, '1' to 5, 'Z' to 6
-- CHECK-NEXT: 2: nothing, '0' to 5, '1' to 7, 'Z' to 8
-- CHECK-NEXT: 3: nothing, '0' to 6, '1' to 8, 'Z' to 9
-- CHECK-NEXT: 4: '0'
-- CHECK-NEXT: 5: '0'
-- CHECK-NEXT: 6: '0'
-- CHECK-NEXT: 7: '0'
-- CHECK-NEXT: 8: '0'
-- CHECK-NEXT: 9: '0'
-- CHECK-NEXT: sources of b1: item 24, item 26; by work.p.low[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: 'Z', 'Z' to 0, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: '0', '0' '1' 'Z' to 1
-- CHECK-NEXT: 2: '1', '0' to 1, '1' 'Z' to 2
-- CHECK-NEXT: sources of r1: item 25, item 27; by work.p.low[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: 'Z', 'Z' to 0, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: '0', '0' '1' 'Z' to 1
-- CHECK-NEXT: 2: '1', '0' to 1, '1' 'Z' to 2
-- CHECK-NEXT: sources of o: item 22; unresolved
-- CHECK-NEXT: sources of p: item 23; unresolved
-- FILE: t.vhd
package p is
  type wire is ('0', '1', 'Z');
  type wires is array (natural range <>) of wire;
  function low(s : wires) return wire;
  function count(s : wires) return wire;
  function back(s : wires) return wire;
  function alone(s : wires) return wire;
  function twice(s : wires) return wire;
  function ends(s : wires) return wire;
  function couple(s : wires) return wire;
  type pair is record a : wire; b : boolean; end record;
  type pairs is array (natural range <>) of pair;
  function join(s : pairs) return pair;
  subtype level is integer range 0 to 2;
  type levels is array (natural range <>) of level;
  function most(s : levels) return level;
end package;
package body p is
  function low(s : wires) return wire is
    variable r : wire := 'Z';
  begin
    for i in s'range loop
      if s(i) = '0' then return '0'; elsif s(i) = '1' then r := '1'; end if;
    end loop;
    return r;
  end function;
  -- Not only by a loop: a table for each number of sources.
  function count(s : wires) return wire is
    variable n : natural := 0;
  begin
    for i in s'range loop
      if s(i) = '1' then n := n + 1; end if;
    end loop;
    if n > s'length / 2 then return '1'; end if;
    return '0';
  end function;
  function back(s : wires) return wire is
    variable r : wire := 'Z';
  begin
    for i in s'reverse_range loop
      if s(i) /= 'Z' then r := s(i); end if;
    end loop;
    if r = 'Z' then return '1'; end if;
    return 'Z';
  end function;
  -- A single value is returned as it is.
  function alone(s : wires) return wire is
    variable r : wire := '1';
  begin
    if s'length = 1 then return s(s'low); end if;
    for i in s'range loop
      if s(i) /= '1' then r := '0'; end if;
    end loop;
    return r;
  end function;
  -- What it leaves after the first loop over the values does not decide.
  function twice(s : wires) return wire is
    variable n, count : natural := 0;
  begin
    while n < 2 loop
      for i in s'range loop
        if n = 1 and s(i) = 'Z' then count := count + 1; end if;
      end loop;
      n := n + 1;
    end loop;
    if count > 1 then return '0'; end if;
    return '1';
  end function;
  -- Only the number of values decides.
  function couple(s : wires) return wire is
    variable r : wire := '1';
  begin
    for i in s'range loop
      if s(i) = 'Z' then r := '1'; end if;
    end loop;
    if s'length = 2 then return '0'; end if;
    return r;
  end function;
  function ends(s : wires) return wire is begin
    for i in s'low to s'high loop
      if s(i) = '0' then return '0'; end if;
    end loop;
    return '1';
  end function;
  function join(s : pairs) return pair is
    variable r : pair := ('1', false);
  begin
    for i in s'range loop
      if s(i).a = '0' then r.a := '0'; end if;
      r.b := r.b xor s(i).b;
    end loop;
    return r;
  end function;
  function most(s : levels) return level is
    variable r : level := 0;
  begin
    for i in s'range loop r := maximum(r, s(i)); end loop;
    return r;
  end function;
end package body;
use work.p.all;
entity cell is port (i : in wire; o : out wire); end entity;
architecture rtl of cell is begin o <= i; end architecture;
use work.p.all;
entity top is
  port (a, b, c : in wire; e : in boolean; m, n : in level);
end entity;
architecture rtl of top is
  signal s1, s2 : low wire;
  signal s3 : count wire;
  signal s4 : alone wire;
  signal s5 : join pair;
  signal s6 : most level;
  signal s7 : twice wire;
  signal s8 : couple wire;
  signal v : (low) wires(1 downto 0);
  -- Nothing calls the function for the element that has no source.
  signal w : (ends) wires(0 to 1);
  signal one : back wire;
  signal x1 : couple wire;
  signal b1 : low wire bus;
  signal r1 : low wire register;
begin
  s1 <= a; s1 <= b; s1 <= c;
  s2 <= a;
  x : entity work.cell port map (i => b, o => s2);
  s3 <= a; s3 <= b;
  s4 <= a; s4 <= b; s4 <= c;
  s5 <= (a, e); s5 <= (b, false);
  s6 <= m; s6 <= n;
  s7 <= a; s7 <= b;
  s8 <= a; s8 <= b;
  v <= (a, b); v(0) <= c;
  w(0) <= a; w(0) <= b;
  one <= a;
  -- Two ports of a block are two sources of a scalar.
  h : block is
    port (o, p : out wire);
    port map (o => x1, p => x1);
  begin
    o <= a;
    p <= b;
  end block;
  g : block (e) is
  begin
    b1 <= guarded a;
    r1 <= guarded a;
    b1 <= guarded b;
    r1 <= guarded b;
  end block;
end architecture;
