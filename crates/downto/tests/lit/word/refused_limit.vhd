-- A process that takes more steps than its budget is refused with `limit`, and
-- the next one begins with a full budget. A step is an assignment executed or
-- a value joined (WS-15).
-- RUN: downto word --max-steps 4 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (limit) at t.vhd:{{[0-9.]+}}: the assignment takes more than 4 steps to execute
-- CHECK-NEXT: without item: x
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign y : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (c = '1'): a, else b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (limit) at t.vhd:{{[0-9.]+}}: the assignment takes more than 4 steps to execute
-- CHECK-NEXT: without item: z
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign w : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: sources of w: item 1; resolved
-- CHECK-NEXT: sources of x: process 0; resolved
-- CHECK-NEXT: sources of y: item 0; resolved
-- CHECK-NEXT: sources of z: process 2; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0709]: the driver of x has no item: the assignment takes more than 4 steps to execute (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0709]: the driver of z has no item: the assignment takes more than 4 steps to execute (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_logic; s : in std_logic_vector(1 downto 0); w, x, y, z : out std_logic);
end entity;
architecture rtl of top is
begin
  x <= a when c = '1' else b when c = '0' else 'X';
  y <= a when c = '1' else b;
  with s select z <= a when "00" | "01" | "10", b when others;
  w <= a;
end architecture;
