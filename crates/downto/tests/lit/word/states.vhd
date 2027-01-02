-- A variable that keeps its value is a state with an item of its own: a register
-- where an edge gives the value, a latch where a level does. A driver that is
-- computed from it is an item that reads the state, or, where it would be a cycle
-- late, one that stores the same value (WS-8, LRM 6.4.2.4, 14.7.3.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: state 0: variable x of process 2 : type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: state 1: variable y of process 2 : type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: state 2: variable x of process 3 : type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: state 3: variable x of process 4 : type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: state 4: variable n of process 5 : type 4 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: expr 11 : type 9 = (en = '1')
-- CHECK-NEXT: expr 19 : type 9 = (en = '1')
-- CHECK-NEXT: expr 27 : type 9 = (r = '1')
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': a
-- CHECK-NEXT: initial: 3, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register q(1) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a)
-- CHECK-NEXT: initial: 2, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2, 3, 4
-- CHECK-NEXT: item 2: register state 0 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 3: register state 1 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': state 0
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 4: register q(2) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': state 1
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6
-- CHECK-NEXT: item 5: latch state 2 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 11
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 6: assign q(3) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic]((select expr 11: a, else state 2), b)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7, 8
-- CHECK-NEXT: item 7: latch state 3 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 19
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 2, given
-- CHECK-NEXT: item 8: latch q(4) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: ((select expr 19: a, else state 3) = '1')
-- CHECK-NEXT: data: b
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9, 10
-- CHECK-NEXT: item 9: register state 4 : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async expr 27: 0
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (hold < 7): (hold + 1), else 0
-- CHECK-NEXT: initial: 3, given
-- CHECK-NEXT: item 10: register k : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async expr 27: 0
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (state 4 < 7): (state 4 + 1), else 0
-- CHECK-NEXT: initial: 3, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 11
-- CHECK-NEXT: item 11: assign q(5) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 12
-- CHECK-NEXT: item 12: latch q(6) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 13
-- CHECK-NEXT: item 13: assign p : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (0 => a, 1 to 1 => "1" (1 to 1))
-- CHECK-NEXT: sources of q: item 0, item 1, item 4, item 6, item 8, item 11, item 12; elements resolved
-- CHECK-NEXT: sources of k: item 10; unresolved
-- CHECK-NEXT: sources of p: item 13; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c, r, en : in std_logic; q : out std_logic_vector(0 to 6); k : out integer range 0 to 7;
        p : out std_logic_vector(0 to 1));
end entity;
architecture rtl of top is
begin
  -- The driver has the value of the variable from the edge on.
  process (c) variable x : std_logic := '1'; begin
    if rising_edge(c) then x := a; end if;
    q(0) <= x;
  end process;
  process (c) variable x : std_logic := '1'; begin
    if rising_edge(c) then x := a; end if;
    q(1) <= not x;
  end process;
  -- A chain: the second takes what the first had.
  process (c) variable x, y : std_logic; begin
    if rising_edge(c) then
      q(2) <= y;
      y := x;
      x := a;
    end if;
  end process;
  process (all) variable x : std_logic; begin
    if en = '1' then x := a; end if;
    q(3) <= x and b;
  end process;
  -- A state in an enable.
  process (all) variable x : std_logic := '0'; begin
    if en = '1' then x := a; end if;
    if x = '1' then q(4) <= b; end if;
  end process;
  process (c, r) variable n : integer range 0 to 7 := 3; begin
    if r = '1' then
      n := 0;
    elsif rising_edge(c) then
      if n < 7 then n := n + 1; else n := 0; end if;
    end if;
    k <= n;
  end process;
  -- What no run reads is no state.
  process (all) variable x : std_logic; begin
    if en = '1' then x := a; end if;
    q(5) <= b;
  end process;
  -- What a run gives before each read is no state.
  process (all) variable x : std_logic; begin
    if en = '1' then x := a; q(6) <= x; else x := b; end if;
  end process;
  -- A part that no statement assigns has its initial value and is no state.
  process (all) variable x : std_logic_vector(0 to 1) := "01"; begin
    x(0) := a;
    p <= x;
  end process;
end architecture;
