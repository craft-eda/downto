-- Parts of a target that a process assigns on their own have an item each. An
-- index that is not static makes the array around it one part, whose value is an
-- `update` (WS-4, WS-5, LRM 8.1, 14.7.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 2 : type 11 = v(2 downto 0) as type 11
-- CHECK-NEXT: expr 8 : type 13 = (b = '1')
-- CHECK-NEXT: expr 20 : type 4 = v with (i) => a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2
-- CHECK-NEXT: item 0: assign x(3 downto 3) : type 17, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 2(3 downto 3)
-- CHECK-NEXT: item 1: assign x(2 downto 1) : type 18, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 8: "01" (2 downto 1), else expr 2(2 downto 1)
-- CHECK-NEXT: item 2: assign x(0) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 8: '0', else a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3, 4, 5
-- CHECK-NEXT: item 3: assign y(3 downto 3) : type 17, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: v(3 downto 3)
-- CHECK-NEXT: item 4: assign y(2) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: item 5: assign y(1 downto 0) : type 19, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: v(1 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: assign z : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (select (a = '1'): expr 20 with (j) => b, else expr 20) with (0) => '1'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7, 8
-- CHECK-NEXT: item 7: assign p.f : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: item 8: assign p.g : type 5, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "0000" (0 to 3) with (i) => b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: assign q : type 8, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (others => (.0 => a, .1 => v)) with ((i mod 2)).g(j) => b with (1).f => '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 10, 11, 12, 13
-- CHECK-NEXT: item 10: assign m(0, 0) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: item 11: assign m(0, 1) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: item 12: assign m(1, 0) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: item 13: assign m(1, 1) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: sources of x: item 0, item 1, item 2; elements resolved
-- CHECK-NEXT: sources of y: item 3, item 4, item 5; elements resolved
-- CHECK-NEXT: sources of z: item 6; elements resolved
-- CHECK-NEXT: sources of p: item 7, item 8; fields (resolved, elements resolved)
-- CHECK-NEXT: sources of q: item 9; elements fields (resolved, elements resolved)
-- CHECK-NEXT: sources of m: item 10, item 11, item 12, item 13; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b : in std_logic; i, j : in integer range 0 to 3; v : in std_logic_vector(3 downto 0);
        x, y, z : out std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
  type pair is record f : std_logic; g : std_logic_vector(0 to 3); end record;
  type pairs is array (0 to 1) of pair;
  type matrix is array (0 to 1, 0 to 1) of std_logic;
  signal p : pair;
  signal q : pairs;
  signal m : matrix;
begin
  -- Slices that overlap.
  process (all) begin
    x(3 downto 1) <= v(2 downto 0);
    x(0) <= a;
    if b = '1' then
      x(2 downto 0) <= "010";
    end if;
  end process;
  -- A whole, then an element.
  process (all) begin
    y <= v;
    y(2) <= a;
  end process;
  -- An index that is not static.
  process (all) begin
    z <= v;
    z(i) <= a;
    if a = '1' then
      z(j) <= b;
    end if;
    z(0) <= '1';
  end process;
  process (all) begin
    p.f <= a;
    p.g <= (others => '0');
    p.g(i) <= b;
  end process;
  process (all) begin
    q <= (others => (f => a, g => v));
    q(i mod 2).g(j) <= b;
    q(1).f <= '0';
  end process;
  process (all) begin
    m(0, 0) <= a;
    m(0, 1) <= b;
    m(1, 0) <= b;
    m(1, 1) <= a;
  end process;
end architecture;
