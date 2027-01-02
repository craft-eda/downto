-- A condition is known in the branches it decides and in no other. The rest of a
-- choice inside a condition joined with `or` keeps its place, so that a signal of
-- the outer condition that no inner branch asks for has its branch too (WS-5,
-- WS-7, LRM 10.8).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 4 : type 5 = (e = '1')
-- CHECK-NEXT: expr 15 : type 5 = (e = '1')
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q(0) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (r = '1'): (select expr 4: d, else s), expr 4: '1', else '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register q(1) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (r = '1'): (select expr 15: d, else hold), expr 15: s, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign q(2) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (e = '1'): d, else r
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: register q(3) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: async (s = '1'): '1'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: register q(4) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: async (s = '1'): '1'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 3, item 4; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, s, e, d : in std_logic; q : out std_logic_vector(0 to 4));
end entity;
architecture rtl of top is
begin
  -- `e` is '0' in the last branch alone.
  process (all) begin
    if r = '1' then
      if e = '1' then q(0) <= d; else q(0) <= s; end if;
    elsif e = '1' then q(0) <= '1';
    else q(0) <= '0';
    end if;
  end process;
  process (c) begin
    if rising_edge(c) then
      if r = '1' then
        if e = '1' then q(1) <= d; end if;
      elsif e = '1' then q(1) <= s;
      end if;
    end if;
  end process;
  -- Here `e` is known, in the branch for it and after it.
  process (all) begin
    if e = '1' then
      if e = '1' then q(2) <= d; else q(2) <= s; end if;
    elsif e = '1' then q(2) <= '1';
    else q(2) <= r;
    end if;
  end process;
  -- `s` alone sets the register.
  process (c, r, s) begin
    if r = '1' or s = '1' then
      if r = '1' then q(3) <= '0'; else q(3) <= '1'; end if;
    elsif rising_edge(c) then q(3) <= d;
    end if;
  end process;
  process (c, r, s) begin
    if r = '1' or s = '1' or rising_edge(c) then
      if r = '1' then q(4) <= '0'; elsif s = '1' then q(4) <= '1'; else q(4) <= d; end if;
    end if;
  end process;
end architecture;
