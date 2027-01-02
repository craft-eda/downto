-- A static delay goes with the item, with its mechanism and pulse rejection
-- limit, which is the delay where the source gives none. A delay of zero is
-- none (WS-4, LRM 10.5.2.1, 10.5.2.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign u : type 1, start run, reject 2000000 fs inertial after 2000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign v : type 1, start run, transport after 4000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign w : type 1, start run, reject 1000000 fs inertial after 2000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign x : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign y : type 1, start run, reject 2000000 fs inertial after 2000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (c = '1'): a, else b
-- CHECK-NEXT: sources of u: item 0; resolved
-- CHECK-NEXT: sources of v: item 1; resolved
-- CHECK-NEXT: sources of w: item 2; resolved
-- CHECK-NEXT: sources of x: item 3; resolved
-- CHECK-NEXT: sources of y: item 4; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  generic (d : time := 2 ns);
  port (a, b, c : in std_logic; u, v, w, x, y : out std_logic);
end entity;
architecture rtl of top is
begin
  u <= a after d;
  v <= transport a after 2 * d;
  w <= reject 1 ns inertial a after d;
  x <= a after 0 ns;
  y <= a after d when c = '1' else b after 2 ns;
end architecture;
