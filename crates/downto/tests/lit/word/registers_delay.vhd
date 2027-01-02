-- The assignments of a register have one delay. A run that gives the driver the
-- value it has again changes no later one, so the item can run more often than the
-- source assigns (WS-4, WS-7, LRM 10.5.2.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q : type 0, start run, reject 1000000 fs inertial after 1000000 fs, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register p : type 0, start run, transport after 2000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: register t : type 0, start run, reject 1000000 fs inertial after 2000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: x is assigned with different delays
-- CHECK-NEXT: without item: x
-- CHECK-NEXT: sources of q: item 0; resolved
-- CHECK-NEXT: sources of p: item 1; resolved
-- CHECK-NEXT: sources of t: item 2; resolved
-- CHECK-NEXT: sources of x: process 3; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of x has no item: x is assigned with different delays (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, d : in std_logic; q, p, t, x : out std_logic);
end entity;
architecture rtl of top is
begin
  process (c, r) begin
    if r = '1' then q <= '0' after 1 ns; elsif rising_edge(c) then q <= d after 1 ns; end if;
  end process;
  process (c) begin if rising_edge(c) then p <= transport d after 2 ns; end if; end process;
  process (c) begin if rising_edge(c) then t <= reject 1 ns inertial d after 2 ns; end if; end process;
  process (c, r) begin
    if r = '1' then x <= '0'; elsif rising_edge(c) then x <= d after 1 ns; end if;
  end process;
end architecture;
