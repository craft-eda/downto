-- A while loop and a loop without an iteration scheme are executed as long as static
-- values decide that they go on: literals, constants, parameters of loops, and
-- variables that have such a value there (WS-9, LRM 10.10).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 2 : type 1 = a(1)
-- CHECK-NEXT: expr 14 : type 11 = (c = '1')
-- CHECK-NEXT: expr 18 : type 3 = select expr 14: '0', else ieee.std_logic_1164."or"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic]('0', a(1))
-- CHECK-NEXT: expr 22 : type 3 = select expr 14: expr 18, else ieee.std_logic_1164."or"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](expr 18, a(2))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2, 3, 4
-- CHECK-NEXT: item 0: assign q(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a(7)
-- CHECK-NEXT: item 1: assign q(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a(5)
-- CHECK-NEXT: item 2: assign q(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a(3)
-- CHECK-NEXT: item 3: assign q(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 2
-- CHECK-NEXT: item 4: assign s : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 2
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign p : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 14: expr 22, else ieee.std_logic_1164."or"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](expr 22, a(3))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6, 7, 8, 9, 10
-- CHECK-NEXT: item 6: assign r(3 downto 3) : type 15, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "0" (3 downto 3)
-- CHECK-NEXT: item 7: assign r(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '1'
-- CHECK-NEXT: item 8: assign r(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '1'
-- CHECK-NEXT: item 9: assign r(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '1'
-- CHECK-NEXT: item 10: assign n : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 7
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 11
-- CHECK-NEXT: item 11: assign o : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a(2)
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 3; elements resolved
-- CHECK-NEXT: sources of r: item 6, item 7, item 8, item 9; elements resolved
-- CHECK-NEXT: sources of p: item 5; resolved
-- CHECK-NEXT: sources of s: item 4; resolved
-- CHECK-NEXT: sources of o: item 11; resolved
-- CHECK-NEXT: sources of n: item 10; unresolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a : in std_logic_vector(7 downto 0); c : in std_logic;
        q, r : out std_logic_vector(3 downto 0); p, s, o : out std_logic; n : out integer range 0 to 15);
end entity;
architecture rtl of top is
  type state is (idle, run, halt);
  type table is array (state) of integer range 0 to 3;
  constant next_of : table := (idle => 2, run => 0, halt => 1);
begin
  process (all)
    variable i : integer;
  begin
    i := 1;
    while i < 8 loop
      q(i / 2) <= a(i);
      i := i + 2;
    end loop;
    s <= a(i mod 8);
  end process;
  -- The counter has its value behind an exit that a signal decides.
  process (all)
    variable i : integer;
    variable x : std_logic;
  begin
    i := 0;
    x := '0';
    loop
      exit when i = 3;
      i := i + 1;
      next when c = '1';
      x := x or a(i);
    end loop;
    p <= x;
  end process;
  -- A chain through a table and a type.
  process (all)
    variable i : integer range 0 to 3;
    variable count : integer;
  begin
    r <= "0000";
    count := 0;
    i := next_of(idle);
    loop
      r(i) <= '1';
      count := count + 2 ** i;
      exit when state'val(i) = idle;
      i := next_of(state'val(i));
    end loop;
    n <= count;
  end process;
  process (all) begin
    o <= '0';
    for k in state range run to halt loop
      if k = halt then o <= a(state'pos(k)); end if;
    end loop;
  end process;
end architecture;
