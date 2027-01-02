-- A step is a statement executed or a value joined: an if statement joins, for
-- each part that a branch assigns, a value of each branch. The process that takes
-- more is refused with `limit` (WS-15).
-- RUN: downto word --max-steps 8 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (limit) at t.vhd:{{[0-9.]+}}: the process takes more than 8 steps to execute
-- CHECK-NEXT: without item: x, y
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign z : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (c = '1'): b, else a
-- CHECK-NEXT: sources of x: process 0; resolved
-- CHECK-NEXT: sources of y: process 0; resolved
-- CHECK-NEXT: sources of z: item 0; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0709]: the drivers of x and other signals have no items: the process takes more than 8 steps to execute (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_logic; x, y, z : out std_logic);
end entity;
architecture rtl of top is
begin
  -- Four statements, and two values of each of two parts.
  process (all) begin
    if c = '1' then
      x <= a;
      y <= b;
    else
      x <= b;
      y <= a;
    end if;
  end process;
  process (all) begin
    z <= a;
    if c = '1' then
      z <= b;
    end if;
  end process;
end architecture;
