-- The parameter of a loop has no value before the loop is executed, so an assignment to
-- `q(i)` gives the process a driver for all of `q`. An element that no iteration assigns
-- keeps its default value, which its driver has all the time. By hand there is no such
-- driver (WS-5, WS-9, LRM 8.1, 9.4.3, 14.6, 14.7.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2, 3
-- CHECK-NEXT: item 0: latch q(3 downto 3) : type 8, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: (0) (3 downto 3), default
-- CHECK-NEXT: item 1: latch q(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: en
-- CHECK-NEXT: data: a(2)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 2: latch q(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: en
-- CHECK-NEXT: data: a(1)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 3: latch q(0 downto 0) : type 9, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: (0) (0 downto 0), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4, 5
-- CHECK-NEXT: item 4: assign r(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a(2)
-- CHECK-NEXT: item 5: assign r(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6, 7
-- CHECK-NEXT: item 6: latch s(1)(3 downto 1) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: (0, 0, 0) (3 downto 1), default
-- CHECK-NEXT: item 7: assign s(1)(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: latch m : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: (0, 0) (0 to 1), default
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 3; elements resolved
-- CHECK-NEXT: sources of r: item 4, item 5; elements resolved
-- CHECK-NEXT: sources of m: item 8; elements resolved
-- CHECK-NEXT: sources of s: item 6, item 7; elements elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a : in std_logic_vector(3 downto 0); en : in boolean; q, r : out std_logic_vector(3 downto 0);
        m : out std_logic_vector(0 to 1));
end entity;
architecture rtl of top is
  type rows is array (0 to 1) of std_logic_vector(3 downto 0);
  signal s : rows;
begin
  process (all) begin
    for i in 1 to 2 loop
      if en then q(i) <= a(i); end if;
    end loop;
  end process;
  process (all) begin
    r(1) <= a(1);
    r(2) <= a(2);
  end process;
  -- The static prefix is one row.
  process (all) begin
    for i in 0 to 0 loop
      s(1)(i) <= a(i);
    end loop;
  end process;
  -- No iteration is executed.
  process (all) begin
    for i in 1 to 0 loop
      m(i) <= a(i);
    end loop;
  end process;
end architecture;
