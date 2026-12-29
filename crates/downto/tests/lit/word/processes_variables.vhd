-- A variable that is assigned before it is read stands for its value at that
-- point: it changes at once, and a signal has the value it had before the run
-- (WS-5, LRM 10.6.2.1, 14.7.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 2 : type 6 = ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b)
-- CHECK-NEXT: expr 15 : type 11 = v(1 downto 0) as type 11
-- CHECK-NEXT: expr 22 : type 15 = (.0 => a, .1 => v(3 downto 2))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2, 3
-- CHECK-NEXT: item 0: assign q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: item 1: assign r : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 2
-- CHECK-NEXT: item 2: assign s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: h
-- CHECK-NEXT: item 3: assign h : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 2
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): b, (c = '1'): c, else '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6
-- CHECK-NEXT: item 5: assign x : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (3 => a, 2 downto 1 => expr 15, 0 => b)
-- CHECK-NEXT: item 6: assign y : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (3 => a, 2 downto 1 => expr 15, 0 => a)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7, 8
-- CHECK-NEXT: item 7: assign z : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ((expr 22.g with (1) => b & expr 22.f) & v(i)) as type 4
-- CHECK-NEXT: item 8: assign k : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (i + 1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: assign u : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: sources of q: item 0; resolved
-- CHECK-NEXT: sources of r: item 1; resolved
-- CHECK-NEXT: sources of s: item 2; resolved
-- CHECK-NEXT: sources of t: item 4; resolved
-- CHECK-NEXT: sources of u: item 9; resolved
-- CHECK-NEXT: sources of x: item 5; elements resolved
-- CHECK-NEXT: sources of y: item 6; elements resolved
-- CHECK-NEXT: sources of z: item 7; elements resolved
-- CHECK-NEXT: sources of k: item 8; unresolved
-- CHECK-NEXT: sources of h: item 3; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_logic; i : in integer range 0 to 3; v : in std_logic_vector(3 downto 0);
        q, r, s, t, u : out std_logic; x, y, z : out std_logic_vector(3 downto 0);
        k : out integer range 0 to 7);
end entity;
architecture rtl of top is
  type pair is record f : std_logic; g : std_logic_vector(1 downto 0); end record;
  signal h : std_logic;
begin
  -- Read before and after it changes.
  process (all)
    variable n : std_logic;
  begin
    n := a;
    q <= n;
    n := n and b;
    r <= n;
    h <= n;
    s <= h;
  end process;
  -- Assigned in an if statement, and as its condition.
  process (all)
    variable n : std_logic;
    variable is_set : boolean;
  begin
    n := '0';
    is_set := a = '1';
    if is_set then
      n := b;
    elsif c = '1' then
      n := c;
    end if;
    t <= n;
  end process;
  -- In parts, as a whole, and by an alias with other index values.
  process (all)
    variable n : std_logic_vector(3 downto 0);
    alias m : std_logic_vector(0 to 3) is n;
  begin
    n(3) := a;
    n(2 downto 1) := v(1 downto 0);
    m(3) := b;
    x <= n;
    n(0) := n(3);
    y <= n;
  end process;
  -- A record, and an index with a value that is known.
  process (all)
    variable p : pair;
    variable e : integer range 0 to 3;
  begin
    e := 1;
    p := (f => a, g => v(3 downto 2));
    p.g(e) := b;
    e := i;
    z <= p.g & p.f & v(e);
    k <= e + 1;
  end process;
  -- One that no other statement reads.
  process (a)
    variable n : std_logic;
  begin
    n := b;
    u <= a;
  end process;
end architecture;
