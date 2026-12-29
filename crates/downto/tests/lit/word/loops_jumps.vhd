-- `exit` ends a loop and `next` an iteration, also of an outer loop by its label. What
-- follows is executed where none was taken. A loop has the items of the same source
-- unrolled by hand (WS-9, LRM 10.10, 10.11, 10.12).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 54 : type 7 = (a(2) = '1')
-- CHECK-NEXT: expr 69 : type 7 = select expr 54: true, (a(1) = '1'): true, else false
-- CHECK-NEXT: expr 79 : type 7 = (not (a(2) = '1'))
-- CHECK-NEXT: expr 85 : type 7 = (not (a(1) = '1'))
-- CHECK-NEXT: expr 106 : type 7 = (b(0) = '0')
-- CHECK-NEXT: expr 112 : type 7 = (b(2) = '0')
-- CHECK-NEXT: expr 115 : type 1 = select expr 106: '0', expr 112: a(0), else a(2)
-- CHECK-NEXT: expr 117 : type 1 = select (select expr 106: true, expr 112: true, else false): '0', else '1'
-- CHECK-NEXT: expr 130 : type 7 = select (b(0) = '1'): false, else true
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign n : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a(0) = '1'): 0, (a(1) = '1'): 1, (a(2) = '1'): 2, else 3
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign m : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a(0) = '1'): 0, (a(1) = '1'): 1, (a(2) = '1'): 2, else 3
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2, 3, 4
-- CHECK-NEXT: item 2: register q(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (a(2) = '1'): hold, else b(2)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 3: register q(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (a(1) = '1'): hold, else b(1)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 4: register q(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (a(0) = '1'): hold, else b(0)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6, 7
-- CHECK-NEXT: item 5: register r(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select expr 54: hold, else b(2)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 6: register r(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select expr 69: hold, else b(1)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 7: register r(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (select expr 69: true, (a(0) = '1'): true, else false): hold, else b(0)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8, 9, 10
-- CHECK-NEXT: item 8: register s(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select expr 79: b(2), else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 9: register s(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select expr 79: (select expr 85: b(1), else hold), else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 10: register s(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select expr 79: (select expr 85: (select (not (a(0) = '1')): b(0), else hold), else hold), else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 11, 12, 13, 14, 15, 16
-- CHECK-NEXT: item 11: assign t(2 downto 2) : type 9, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "0" (2 downto 2)
-- CHECK-NEXT: item 12: assign t(1) : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 115
-- CHECK-NEXT: item 13: assign t(0) : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 115
-- CHECK-NEXT: item 14: assign u(2 downto 2) : type 9, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "0" (2 downto 2)
-- CHECK-NEXT: item 15: assign u(1) : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 117
-- CHECK-NEXT: item 16: assign u(0) : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 117
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 17, 18, 19
-- CHECK-NEXT: item 17: latch v(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 130
-- CHECK-NEXT: data: c
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 18: latch v(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 130
-- CHECK-NEXT: data: a(1)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 19: assign v(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a(0)
-- CHECK-NEXT: sources of n: item 0; unresolved
-- CHECK-NEXT: sources of m: item 1; unresolved
-- CHECK-NEXT: sources of q: item 2, item 3, item 4; elements resolved
-- CHECK-NEXT: sources of r: item 5, item 6, item 7; elements resolved
-- CHECK-NEXT: sources of s: item 8, item 9, item 10; elements resolved
-- CHECK-NEXT: sources of t: item 11, item 12, item 13; elements resolved
-- CHECK-NEXT: sources of u: item 14, item 15, item 16; elements resolved
-- CHECK-NEXT: sources of v: item 17, item 18, item 19; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b : in std_logic_vector(2 downto 0); c : in std_logic;
        n, m : out integer range 0 to 3; q, r, s, t, u, v : out std_logic_vector(2 downto 0));
end entity;
architecture rtl of top is
begin
  -- The first element that is '1', and the same by hand.
  process (all) begin
    n <= 3;
    for i in 0 to 2 loop
      if a(i) = '1' then
        n <= i;
        exit;
      end if;
    end loop;
  end process;
  process (all) begin
    m <= 3;
    if a(0) = '1' then
      m <= 0;
    elsif a(1) = '1' then
      m <= 1;
    elsif a(2) = '1' then
      m <= 2;
    end if;
  end process;
  -- What an iteration skips keeps its value.
  process (c) begin
    if rising_edge(c) then
      for i in a'range loop
        next when a(i) = '1';
        q(i) <= b(i);
      end loop;
    end if;
  end process;
  process (c) begin
    if rising_edge(c) then
      for i in a'range loop
        exit when a(i) = '1';
        r(i) <= b(i);
      end loop;
    end if;
  end process;
  process (c) begin
    if rising_edge(c) then
      if not (a(2) = '1') then
        s(2) <= b(2);
        if not (a(1) = '1') then
          s(1) <= b(1);
          if not (a(0) = '1') then
            s(0) <= b(0);
          end if;
        end if;
      end if;
    end if;
  end process;
  -- The outer loop, by its label, and jumps that static values decide.
  process (all) begin
    t <= "000";
    u <= "000";
    outer : for i in 0 to 2 loop
      inner : for j in 0 to 2 loop
        next inner when j = 1;
        next outer when b(j) = '0';
        exit outer when i = 2;
        t(i) <= a(j);
      end loop inner;
      u(i) <= '1';
    end loop outer;
  end process;
  -- A latch for what an exit can skip.
  process (all) begin
    for i in 0 to 1 loop
      v(i) <= a(i);
      exit when b(i) = '1';
      v(2) <= c;
    end loop;
  end process;
end architecture;
