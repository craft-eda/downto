-- A set and reset by level are asynchronous branches, which come before the
-- clock. A reset before the edge branch, after it, around it or in front of an
-- edge joined with it gives the same item. A target that the reset leaves alone
-- has no such branch, and its data holds (WS-5, WS-7, RTL 6.1.3.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 55 : type 5 = (r = '1')
-- CHECK-NEXT: expr 71 : type 5 = (en = '1')
-- CHECK-NEXT: expr 73 : type 5 = (r = '1')
-- CHECK-NEXT: expr 75 : type 5 = (s = '1')
-- CHECK-NEXT: expr 92 : type 5 = (l = '0')
-- CHECK-NEXT: expr 93 : type 5 = (l = '1')
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q(0) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register q(1) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: register q(2) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: register q(3) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: register q(4) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: register q(5) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: async (s = '1'): '1'
-- CHECK-NEXT: async (l = '1'): a
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: register q(6) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: async (s = '1'): '1'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7, 8
-- CHECK-NEXT: item 7: register q(7) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async expr 55: '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 8: register q(8) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select expr 55: hold, else a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9, 10
-- CHECK-NEXT: item 9: register q(9) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 10: register q(10) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 11
-- CHECK-NEXT: item 11: register q(11) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async select expr 71: (select expr 73: true, expr 75: true, else false), else false: select expr 73: '0', else '1'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select expr 71: (select expr 73: '0', expr 75: '1', else d), else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 12
-- CHECK-NEXT: item 12: register q(12) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: async select expr 92: false, expr 93: false, else true: '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select expr 92: a, expr 93: d, else '0'
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 13, 14
-- CHECK-NEXT: item 13: register q(13) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (ieee.std_logic_1164."or"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](r, s) = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 14: assign x : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 15
-- CHECK-NEXT: item 15: register q(14) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (s = '1'): hold, else d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 3, item 4, item 5, item 6, item 7, item 8, item 9, item 10, item 11, item 12, item 13, item 15; elements resolved
-- CHECK-NEXT: sources of x: item 14; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, s, l, en, a, d : in std_logic; q : out std_logic_vector(0 to 14); x : out std_logic);
end entity;
architecture rtl of top is
begin
  -- Before, after, around, in front of the edge in a condition for both.
  process (c, r) begin if r = '1' then q(0) <= '0'; elsif rising_edge(c) then q(0) <= d; end if; end process;
  process (c, r) begin
    if rising_edge(c) then q(1) <= d; end if;
    if r = '1' then q(1) <= '0'; end if;
  end process;
  process (c, r) begin
    if r = '1' then q(2) <= '0'; else if rising_edge(c) then q(2) <= d; end if; end if;
  end process;
  process (c, r) begin
    if r = '1' or rising_edge(c) then
      if r = '1' then q(3) <= '0'; else q(3) <= d; end if;
    end if;
  end process;
  process (c, r) begin
    if (en = '1' and rising_edge(c)) or r = '1' then
      if r = '1' then q(4) <= '0'; elsif en = '1' and rising_edge(c) then q(4) <= d; end if;
    end if;
  end process;
  -- Several, with a value from a signal.
  process (c, r, s, l, a) begin
    if r = '1' then q(5) <= '0';
    elsif s = '1' then q(5) <= '1';
    elsif l = '1' then q(5) <= a;
    elsif rising_edge(c) then q(5) <= d;
    end if;
  end process;
  -- The last one of two that follow the edge counts.
  process (c, r, s) begin
    if rising_edge(c) then q(6) <= d; end if;
    if s = '1' then q(6) <= '1'; end if;
    if r = '1' then q(6) <= '0'; end if;
  end process;
  -- The reset is for one of two targets.
  process (c, r) begin
    if r = '1' then q(7) <= '0'; elsif rising_edge(c) then q(7) <= d; q(8) <= a; end if;
  end process;
  process (c, r) begin
    if rising_edge(c) then q(9) <= d; q(10) <= a; end if;
    if r = '1' then q(9) <= '0'; end if;
  end process;
  -- Conditions around both.
  process (c, r, s, en) begin
    if en = '1' then
      if r = '1' then q(11) <= '0'; elsif s = '1' then q(11) <= '1'; elsif rising_edge(c) then q(11) <= d; end if;
    end if;
  end process;
  -- Edges apart in the branches of another condition, and one with an
  -- assignment that needs none.
  process (c, r, l) begin
    if r = '1' then q(12) <= '0';
    elsif l = '0' then if rising_edge(c) then q(12) <= a; end if;
    elsif l = '1' then if rising_edge(c) then q(12) <= d; end if;
    else q(12) <= '0';
    end if;
  end process;
  -- A condition from a variable, and an assignment outside the edge branch.
  process (c, r, s, a)
    variable n : std_logic;
  begin
    n := r or s;
    if n = '1' then q(13) <= '0'; elsif rising_edge(c) then q(13) <= d; end if;
    x <= not a;
  end process;
  -- A branch without a statement, in which the register keeps its value.
  process (c, r, s) begin
    if r = '1' then q(14) <= '0'; elsif s = '1' then null; elsif rising_edge(c) then q(14) <= d; end if;
  end process;
end architecture;
