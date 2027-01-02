-- An assignment that gives 'Z' on some paths is a three-state driver: a choice between
-- a value and 'Z', in a conditional or a selected assignment, is one item with the
-- condition under which it has another value. Two such assignments are two items of one
-- signal. An arm of 'Z' may be any, or several, and a delay that all paths have is that
-- of the item. 'Z' on every path is a value like any other. The signal need not have a
-- resolution function or a second driver (WS-10, RTL 6.3.1, LRM 16.8.2.4.10).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 10 : type 6 = (en = '1')
-- CHECK-NEXT: expr 21 : type 6 = (en = '1')
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: tristate t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: tristate t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (oe = '1')
-- CHECK-NEXT: data: b
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: tristate y : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 10: true, (oe = '1'): false, else true
-- CHECK-NEXT: data: select expr 10: a, else b
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: tristate q : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 21: true, (oe = '1'): true, else false
-- CHECK-NEXT: data: select expr 21: d, else e
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: tristate u : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select ((en = '1') or (oe = '1')): false, else true
-- CHECK-NEXT: data: a
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: tristate v : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: case i, 0 | 2: true, 1: false, 3 to 5: true, others: false
-- CHECK-NEXT: data: case i, 0 | 2: d, others: e
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: tristate w : type 3, start run, reject 1000000 fs inertial after 2000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign x : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "ZZZZ" (3 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: assign z : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): 'Z', else 'Z'
-- CHECK-NEXT: sources of y: item 2; resolved
-- CHECK-NEXT: sources of q: item 3; elements resolved
-- CHECK-NEXT: sources of u: item 4; unresolved
-- CHECK-NEXT: sources of t: item 0, item 1; resolved
-- CHECK-NEXT: sources of v: item 5; elements resolved
-- CHECK-NEXT: sources of w: item 6; elements resolved
-- CHECK-NEXT: sources of x: item 7; elements resolved
-- CHECK-NEXT: sources of z: item 8; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (
    a, b, en, oe : in std_logic;
    d, e : in std_logic_vector(3 downto 0);
    i : in integer range 0 to 7;
    y : out std_logic;
    q : inout std_logic_vector(3 downto 0);
    u : buffer std_ulogic
  );
end entity;
architecture rtl of top is
  signal t : std_logic;
  signal v, w, x : std_logic_vector(3 downto 0);
  signal z : std_logic := 'Z';
begin
  t <= a when en = '1' else 'Z';
  t <= b when oe = '1' else 'Z';
  y <= a when en = '1' else 'Z' when oe = '1' else b;
  q <= d when en = '1' else e when oe = '1' else (others => 'Z');
  u <= 'Z' when en = '1' or oe = '1' else a;
  with i select v <= d when 0 | 2, "ZZZZ" when 1, e when 3 to 5, "ZZZZ" when others;
  w <= reject 1 ns inertial d after 2 ns when en = '1' else "ZZZZ" after 2 ns;
  x <= "ZZZZ";
  z <= 'Z' when en = '1' else 'Z';
end architecture;
