-- A for loop is executed once for each value of its range from left to right, with its
-- parameter as a constant. Each element that it assigns is a part of its own, and a
-- descending range, one without values and an inner range that depends on the outer
-- parameter have the iterations of the standard (WS-9, LRM 10.10).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: state 0: variable x(2) of process 4 : type 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: state 1: variable x(1) of process 4 : type 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: state 2: variable x(0) of process 4 : type 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: expr 31 : type 10 = (en = '1')
-- CHECK-NEXT: expr 50 : type 1 = a(2)
-- CHECK-NEXT: expr 61 : type 1 = a(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2, 3
-- CHECK-NEXT: item 0: assign q(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a(3), b(0))
-- CHECK-NEXT: item 1: assign q(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a(2), b(1))
-- CHECK-NEXT: item 2: assign q(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a(1), b(2))
-- CHECK-NEXT: item 3: assign q(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a(0), b(3))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4, 5, 6, 7
-- CHECK-NEXT: item 4: register r(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': b(2)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 5: register r(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': b(1)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 6: register r(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': b(0)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 7: register r(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': a(0)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8, 9, 10, 11
-- CHECK-NEXT: item 8: latch s(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 31
-- CHECK-NEXT: data: a(1)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 9: latch s(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 31
-- CHECK-NEXT: data: a(0)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 10: latch s(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 31
-- CHECK-NEXT: data: a(3)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 11: latch s(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 31
-- CHECK-NEXT: data: a(2)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 12, 13
-- CHECK-NEXT: item 12: assign p : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."xor"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](ieee.std_logic_1164."xor"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](ieee.std_logic_1164."xor"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic]('0', a(0)), a(1)), expr 50)
-- CHECK-NEXT: item 13: assign n : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 50
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 14, 15, 16, 17
-- CHECK-NEXT: item 14: register state 0 : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': state 1
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 15: register state 1 : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': state 2
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 16: register state 2 : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': en
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 17: register t : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': (3 => state 0, 2 => state 1, 1 => state 2, 0 => en)
-- CHECK-NEXT: initial: (0, 0, 0, 0) (3 downto 0), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 18, 19, 20, 21, 22, 23
-- CHECK-NEXT: item 18: assign u(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a(1)
-- CHECK-NEXT: item 19: assign u(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 61
-- CHECK-NEXT: item 20: assign u(1 downto 1) : type 12, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "0" (1 downto 1)
-- CHECK-NEXT: item 21: assign u(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 61
-- CHECK-NEXT: item 22: assign v(3 downto 2) : type 15, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b(2 downto 1) as type 15
-- CHECK-NEXT: item 23: assign v(1 downto 0) : type 13, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b(1 downto 0)
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 3; elements resolved
-- CHECK-NEXT: sources of r: item 4, item 5, item 6, item 7; elements resolved
-- CHECK-NEXT: sources of s: item 8, item 9, item 10, item 11; elements resolved
-- CHECK-NEXT: sources of t: item 17; elements resolved
-- CHECK-NEXT: sources of u: item 18, item 19, item 20, item 21; elements resolved
-- CHECK-NEXT: sources of v: item 22, item 23; elements resolved
-- CHECK-NEXT: sources of p: item 12; resolved
-- CHECK-NEXT: sources of n: item 13; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b : in std_logic_vector(3 downto 0); c, en : in std_logic;
        q, r, s, t, u, v : out std_logic_vector(3 downto 0); p, n : out std_logic);
end entity;
architecture rtl of top is
  type table is array (0 to 3) of integer range 0 to 3;
  constant swap : table := (2, 3, 0, 1);
begin
  -- Combinational.
  process (all) begin
    for i in a'range loop
      q(i) <= a(i) and b(3 - i);
    end loop;
  end process;
  -- Registers, a shift among them.
  process (c) begin
    if rising_edge(c) then
      r(0) <= a(0);
      for i in 1 to 3 loop
        r(i) <= b(i - 1);
      end loop;
    end if;
  end process;
  -- Latches.
  process (all) begin
    for i in 3 downto 0 loop
      if en = '1' then
        s(swap(i)) <= a(i);
      end if;
    end loop;
  end process;
  -- A variable that each iteration reads, and the last assignment counts.
  process (all)
    variable x : std_logic;
  begin
    x := '0';
    for i in 0 to 2 loop
      x := x xor a(i);
      n <= a(i);
    end loop;
    p <= x;
  end process;
  -- A stored variable, element by element.
  process (c)
    variable x : std_logic_vector(3 downto 0);
  begin
    if rising_edge(c) then
      for i in 3 downto 1 loop
        x(i) := x(i - 1);
      end loop;
      x(0) := en;
      t <= x;
    end if;
  end process;
  -- Loops in each other, slices, and ranges without values.
  process (all) begin
    u <= "0000";
    for i in 0 to 1 loop
      for j in i downto 0 loop
        u(2 * i + j) <= a(j);
      end loop;
      for j in 1 to i - 1 loop
        u <= b;
      end loop;
      v(2 * i + 1 downto 2 * i) <= b(i + 1 downto i);
    end loop;
  end process;
end architecture;
