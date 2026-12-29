-- A register can have a clock branch for each of several edges, in the order in
-- which they decide when two occur in one cycle: the order of the source for
-- `elsif`, the reverse for separate if statements, where the last assignment
-- counts. Each target has the clocks that matter to it (WS-7, LRM 10.5.2.2, RTL
-- 6.1.3.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 31 : type 5 = (en = '1')
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q(0) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising a from '0' 'L' to '1' 'H': x
-- CHECK-NEXT: rising b from '0' 'L' to '1' 'H': y
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register q(1) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising b from '0' 'L' to '1' 'H': y
-- CHECK-NEXT: rising a from '0' 'L' to '1' 'H': x
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: register q(2) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: falling b from '1' 'H' to '0' 'L': y
-- CHECK-NEXT: rising a from '0' 'L' to '1' 'H': select (en = '1'): x, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: register q(3) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising a from '0' 'L' to '1' 'H': x
-- CHECK-NEXT: falling a from '1' 'H' to '0' 'L': y
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: register q(4) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising a from '0' 'L' to '1' 'H': select expr 31: x, else hold
-- CHECK-NEXT: falling a from '1' 'H' to '0' 'L': select expr 31: y, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6
-- CHECK-NEXT: item 5: register q(5) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising a from '0' 'L' to '1' 'H': x
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 6: register q(6) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising b from '0' 'L' to '1' 'H': y
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: register q(7) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising a from '0' 'L' to '1' 'H': x
-- CHECK-NEXT: rising b from '0' 'L' to '1' 'H': x
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 3, item 4, item 5, item 6, item 7; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, r, en, x, y : in std_logic; q : out std_logic_vector(0 to 7));
end entity;
architecture rtl of top is
begin
  process (a, b, r) begin
    if r = '1' then q(0) <= '0';
    elsif rising_edge(a) then q(0) <= x;
    elsif rising_edge(b) then q(0) <= y;
    end if;
  end process;
  process (a, b) begin
    if rising_edge(a) then q(1) <= x; end if;
    if rising_edge(b) then q(1) <= y; end if;
  end process;
  -- The later one decides on every path, the earlier one on some.
  process (a, b) begin
    if rising_edge(a) then if en = '1' then q(2) <= x; end if; end if;
    if falling_edge(b) then q(2) <= y; end if;
  end process;
  -- Both edges of one clock, which cannot occur at once.
  process (a, r) begin
    if r = '1' then q(3) <= '0';
    elsif rising_edge(a) then q(3) <= x;
    elsif falling_edge(a) then q(3) <= y;
    end if;
  end process;
  process (a) begin
    if rising_edge(a) then if en = '1' then q(4) <= x; end if; end if;
    if falling_edge(a) then if en = '1' then q(4) <= y; end if; end if;
  end process;
  -- A target for each clock.
  process (a, b) begin
    if rising_edge(a) then q(5) <= x; end if;
    if rising_edge(b) then q(6) <= y; end if;
  end process;
  -- The same value from both.
  process (a, b) begin if rising_edge(a) or rising_edge(b) then q(7) <= x; end if; end process;
end architecture;
