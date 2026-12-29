-- A driver that gets a variable, which itself got the value of the signal, keeps what
-- the signal had at the start and not what the variable had. Where both are the same
-- the latch needs no store for the variable (WS-6, WS-8).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: state 0: variable x of process 0 : type 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: expr 2 : type 3 = (i = 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1
-- CHECK-NEXT: item 0: latch state 0 : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 2
-- CHECK-NEXT: data: s
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 1: latch s : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 2: false, else true
-- CHECK-NEXT: data: state 0
-- CHECK-NEXT: initial: 3, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: latch t : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of s: item 1; resolved
-- CHECK-NEXT: sources of t: item 2; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (i : in integer range 0 to 3);
end entity;
architecture rtl of top is
  signal s : std_logic := '1';
  signal t : std_logic;
begin
  process (i, s)
    variable x : std_logic;
  begin
    if i = 0 then x := s; end if;
    s <= x;
  end process;
  process (i, t)
    variable x : std_logic;
  begin
    if i = 0 then x := t; end if;
    t <= x;
  end process;
end architecture;
