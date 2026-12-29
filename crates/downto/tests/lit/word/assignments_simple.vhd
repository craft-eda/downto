-- A simple concurrent assignment is one item, whose defining process assigns
-- the same value. Without a signal to read it runs once. The value has the
-- index values of the target, and an alias gives those of its object (WS-4,
-- WS-6, LRM 10.5.2.1, 11.6).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign y : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign z : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign u : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: v as type 4
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign s(6) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign s(5 downto 4) : type 20, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: v(1 downto 0) as type 14 as type 20
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign s(3 downto 0) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: k
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: assign t(7 downto 4) : type 11, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "1-U0" (7 downto 4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign t(3 downto 0) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](v(3)) & v(2 downto 0)) as type 3
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: assign i : type 6, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (i + 1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: assign w : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 0.5
-- CHECK-NEXT: process named in block 0 at t.vhd:{{[0-9.]+}}: items 10
-- CHECK-NEXT: item 10: assign c : type 8, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (v(i) = 'H')
-- CHECK-NEXT: sources of y: item 0; resolved
-- CHECK-NEXT: sources of z: item 1; resolved
-- CHECK-NEXT: sources of u: item 2; elements resolved
-- CHECK-NEXT: sources of s: item 3, item 4, item 5; elements resolved
-- CHECK-NEXT: sources of t: item 6, item 7; elements resolved
-- CHECK-NEXT: sources of i: item 8; unresolved
-- CHECK-NEXT: sources of w: item 9; unresolved
-- CHECK-NEXT: sources of c: item 10; unresolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  generic (n : natural := 4);
  port (a, b : in std_logic; v : in std_logic_vector(n - 1 downto 0);
        y, z : out std_logic; u : out std_logic_vector(1 to n));
end entity;
architecture rtl of top is
  constant k : std_logic_vector(3 downto 0) := "10LH";
  signal s, t : std_logic_vector(7 downto 0);
  alias high : std_logic_vector(0 to 3) is s(7 downto 4);
  signal i : integer range 0 to 15;
  signal w : real;
  signal c : boolean;
begin
  y <= a and b;
  z <= '0';
  u <= v;
  high(1) <= a;
  high(2 to 3) <= v(1 downto 0);
  s(3 downto 0) <= k;
  t(7 downto 4) <= "1-U0";
  t(3 downto 0) <= not v(3) & v(2 downto 0);
  i <= i + 1 after 0 ns;
  w <= 0.5;
  named : c <= v(i) = 'H';
end architecture;
