-- A selected assignment that gives its target no value for a choice, or the value that
-- the driver has, is a latch. One of them that a process executes is a case statement, for
-- a variable too. A target that others can drive is read like any other signal (WS-6,
-- WS-8, WS-9, LRM 10.5.2.1, 10.5.4, 10.6.4, 10.9, 11.6).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: latch q(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: case v, "00" (0 to 1): true, "01" (0 to 1): true, others: false
-- CHECK-NEXT: data: case v, "00" (0 to 1): a, others: b
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: latch q(1) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: case? v, "0-" (0 to 1): true, "11" (0 to 1): false, others: true
-- CHECK-NEXT: data: case? v, "0-" (0 to 1): a, others: b
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: latch q(2) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: case i, 0 to 1: false, others: true
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign z : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case i, 0: z, others: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: latch q(3) : type 2, start run, reject 1000000 fs inertial after 1000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: case i, 0: false, others: true
-- CHECK-NEXT: data: case i, 1 | 2: a, others: b
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6
-- CHECK-NEXT: item 5: latch r : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: case i, 0: true, 1: false, others: true
-- CHECK-NEXT: data: case i, 0: a, others: b
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 6: latch s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: case? v, "1-" (0 to 1): true, "00" (0 to 1): true, others: false
-- CHECK-NEXT: data: case? v, "1-" (0 to 1): a, others: b
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: register t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': case v, "00" (0 to 1): '0', "11" (0 to 1): a, others: hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 4; elements resolved
-- CHECK-NEXT: sources of z: item 3; resolved
-- CHECK-NEXT: sources of r: item 5; resolved
-- CHECK-NEXT: sources of s: item 6; resolved
-- CHECK-NEXT: sources of t: item 7; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_logic; v : in std_logic_vector(1 downto 0); i : in integer range 0 to 3;
        q : buffer std_logic_vector(0 to 3); z : inout std_logic; r, s, t, u : out std_logic);
end entity;
architecture rtl of top is
begin
  with v select q(0) <= a when "00", b when "01", unaffected when others;
  with v select? q(1) <= a when "0-", unaffected when "11", b when others;
  with i select q(2) <= q(2) when 0 to 1, a when others;
  with i select z <= z when 0, a when others;
  with i select q(3) <= unaffected when 0, a after 1 ns when 1 | 2, b after 1 ns when others;
  process (all)
    variable x : std_logic;
  begin
    with i select r <= a when 0, unaffected when 1, b when others;
    with v select? x := a when "1-", b when "00", x when others;
    s <= x;
  end process;
  process (c) begin
    if rising_edge(c) then
      with v select t <= '0' when "00", a when "11", unaffected when others;
    end if;
  end process;
  -- Nothing is assigned.
  with i select u <= unaffected when 0, unaffected when others;
end architecture;
