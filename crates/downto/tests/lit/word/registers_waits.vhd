-- A process that waits in one place, first or last, has the registers of one
-- with a sensitivity list. With a condition the wait is an if statement around
-- the rest. A wait for one signal alone makes its level an edge. A register with
-- asynchronous branches begins with the wait where the process does (WS-4, WS-5,
-- WS-7, LRM 10.2, 14.7.5.2, RTL 6.1.3.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register q(1) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': select (en = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: register q(2) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: register q(3) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: falling c from 'U' 'X' '1' 'Z' 'W' 'L' 'H' '-' to '0': select (en = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: register q(4) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: register q(5) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: register q(6) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: register q(7) : type 2, start wait on r, c, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: register q(8) : type 2, start wait on s, r, c, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: async (s = '1'): '1'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: register q(9) : type 2, start wait on r, c, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 10
-- CHECK-NEXT: item 10: register q(14) : type 2, start wait on r, s, c, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: async (s = '1'): '1'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 11
-- CHECK-NEXT: item 11: register q(10) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 12
-- CHECK-NEXT: item 12: register q(11) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 13
-- CHECK-NEXT: item 13: register q(12) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 14
-- CHECK-NEXT: item 14: register q(13) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 15
-- CHECK-NEXT: item 15: register q(15) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 3, item 4, item 5, item 6, item 7, item 8, item 9, item 10, item 11, item 12, item 13, item 14, item 15; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, s, en, d : in std_logic; q : out std_logic_vector(0 to 15));
end entity;
architecture rtl of top is
begin
  process begin wait until rising_edge(c); q(0) <= d; end process;
  process begin wait until c'event and c = '1' and en = '1'; q(1) <= d; end process;
  process begin wait until c = '1'; q(2) <= d; end process;
  process begin wait on c until c = '0' and en = '1'; q(3) <= d; end process;
  process begin wait on c, en until c'event and c = '1'; q(4) <= d; end process;
  process begin wait on c; if rising_edge(c) then q(5) <= d; end if; end process;
  process begin wait until not c'stable and c = '1'; q(6) <= d; end process;
  -- Asynchronous branches.
  process begin
    wait until r = '1' or rising_edge(c);
    if r = '1' then q(7) <= '0'; else q(7) <= d; end if;
  end process;
  process begin
    wait on s, r, c until s = '1' or r = '1' or rising_edge(c);
    if r = '1' then q(8) <= '0'; elsif s = '1' then q(8) <= '1'; elsif rising_edge(c) then q(8) <= d; end if;
  end process;
  process begin
    wait on r, c;
    if r = '1' then q(9) <= '0'; elsif rising_edge(c) then q(9) <= d; end if;
  end process;
  process begin
    wait until r = '1' or s = '1' or rising_edge(c);
    if r = '1' then q(14) <= '0'; elsif s = '1' then q(14) <= '1'; else q(14) <= d; end if;
  end process;
  -- A level that is no edge, around one.
  process begin wait on en, c until en = '1'; if rising_edge(c) then q(10) <= d; end if; end process;
  -- Last.
  process begin if rising_edge(c) then q(11) <= d; end if; wait on c; end process;
  process begin
    if r = '1' then q(12) <= '0'; elsif rising_edge(c) then q(12) <= d; end if;
    wait on c, r;
  end process;
  process begin
    if rising_edge(c) then q(13) <= d; end if;
    wait until rising_edge(c);
  end process;
  process begin
    if r = '1' then q(15) <= '0'; elsif rising_edge(c) then q(15) <= d; end if;
    wait until r = '1' or rising_edge(c);
  end process;
end architecture;
