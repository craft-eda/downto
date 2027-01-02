-- A process that can leave a driver as it was has a latch for it, and so has a
-- variable that can keep its value from an earlier run and is read. A second run
-- for the same signals has to leave the same, or the item has the value of further
-- runs (WS-5, WS-8, LRM 6.4.2.4, 10.8, 14.7.3.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: state 0: variable n(3 downto 1) of process 6 : type 9 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: expr 6 : type 6 = (en = '1')
-- CHECK-NEXT: expr 33 : type 6 = (en = '1')
-- CHECK-NEXT: expr 36 : type 9 = (others => a)(3 downto 1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: latch q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1, 2
-- CHECK-NEXT: item 1: assign r : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 6: a, else b
-- CHECK-NEXT: item 2: latch s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 6
-- CHECK-NEXT: data: b
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: latch x : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: true
-- CHECK-NEXT: data: hold with (3) => a with (i) => b
-- CHECK-NEXT: initial: (0, 0, 0, 0) (3 downto 0), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4, 5, 6
-- CHECK-NEXT: item 4: assign y(3 downto 2) : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "00" (3 downto 2)
-- CHECK-NEXT: item 5: latch y(1) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select (en = '1'): false, else true
-- CHECK-NEXT: data: '0'
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 6: assign y(0 downto 0) : type 8, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "0" (0 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7, 8
-- CHECK-NEXT: item 7: latch t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 8: assign u : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: read before assigned: n at t.vhd:{{[0-9.]+}}, assigned at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: item 9: assign v : type 0, start run, settled, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 10, 11, 12
-- CHECK-NEXT: item 10: latch state 0 : type 9, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 33
-- CHECK-NEXT: data: expr 36
-- CHECK-NEXT: initial: (0, 0, 0) (3 downto 1), default
-- CHECK-NEXT: item 11: assign w : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: item 12: assign z : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (3 downto 1 => (select expr 33: expr 36, else state 0), 0 => b)
-- CHECK-NEXT: sources of q: item 0; resolved
-- CHECK-NEXT: sources of r: item 1; resolved
-- CHECK-NEXT: sources of s: item 2; resolved
-- CHECK-NEXT: sources of t: item 7; resolved
-- CHECK-NEXT: sources of u: item 8; resolved
-- CHECK-NEXT: sources of v: item 9; resolved
-- CHECK-NEXT: sources of w: item 11; resolved
-- CHECK-NEXT: sources of x: item 3; elements resolved
-- CHECK-NEXT: sources of y: item 4, item 5, item 6; elements resolved
-- CHECK-NEXT: sources of z: item 12; elements resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0921]: variable n is read before the process assigns it
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: it is assigned here
-- CHECK-NOT: warning
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, en : in std_logic; i : in integer range 0 to 3;
        q, r, s, t, u, v, w : out std_logic; x, y, z : buffer std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
begin
  process (all) begin
    if en = '1' then
      q <= a;
    end if;
  end process;
  process (all) begin
    if en = '1' then
      r <= a;
      s <= b;
    else
      r <= b;
    end if;
  end process;
  process (all) begin
    x(3) <= a;
    x(i) <= b;
  end process;
  process (all) begin
    y <= (others => '0');
    if en = '1' then
      y(1) <= y(1);
    end if;
  end process;
  -- The driver is there, whether or not the assignment is executed.
  process (all) begin
    if false then
      t <= a;
    end if;
    u <= a;
  end process;
  process (all)
    variable n : std_logic;
  begin
    v <= n;
    n := a;
  end process;
  process (all)
    variable n : std_logic_vector(3 downto 0);
  begin
    if en = '1' then
      n := (others => a);
    end if;
    n(0) := b;
    w <= n(0);
    z <= n;
  end process;
end architecture;
