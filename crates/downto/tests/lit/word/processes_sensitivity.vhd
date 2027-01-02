-- A process has to wait for the signals that its results read. An assignment
-- that a later one replaces, a condition without effect and an assertion give no
-- result. A signal is in the list if all its elements are, and a longer list
-- changes nothing (WS-5, LRM 10.2, 11.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign r : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: left out: assertion at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2, 3
-- CHECK-NEXT: item 2: assign s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: v(i)
-- CHECK-NEXT: item 3: assign x : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: v
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."xor"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](v(0), v(1))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign u : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: w(1)
-- CHECK-NEXT: sources of q: item 0; resolved
-- CHECK-NEXT: sources of r: item 1; resolved
-- CHECK-NEXT: sources of s: item 2; resolved
-- CHECK-NEXT: sources of t: item 4; resolved
-- CHECK-NEXT: sources of u: item 5; resolved
-- CHECK-NEXT: sources of x: item 3; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_logic; i : in integer range 0 to 1; v, w : in std_logic_vector(1 downto 0);
        q, r, s, t, u : out std_logic; x : out std_logic_vector(1 downto 0));
end entity;
architecture rtl of top is
begin
  process (a, b, c) begin
    q <= a;
  end process;
  process (a) begin
    r <= b;
    r <= a;
    if c = '1' then
      null;
    end if;
    assert b = '0';
  end process;
  process (v(0), v(1), i) begin
    x <= v;
    s <= v(i);
  end process;
  process (v) begin
    t <= v(0) xor v(1);
  end process;
  process (w(1)) begin
    u <= w(1);
  end process;
end architecture;
