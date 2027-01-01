-- An assignment of null in a process turns a driver off like the one of a guarded
-- assignment: a three-state driver on a level, and a hold for a sole driver of kind
-- register, also in a register and next to a path that keeps the value. A driver that
-- is off on every path is never on. The delay of null is that of the item, and 'Z' can
-- be part of the data (WS-10, LRM 10.5.2.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: state 0: variable x of process 5 : type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: expr 6 : type 2 = (en = '1')
-- CHECK-NEXT: expr 23 : type 2 = (en = '1')
-- CHECK-NEXT: expr 34 : type 2 = (r = '1')
-- CHECK-NEXT: expr 44 : type 2 = (en = '1')
-- CHECK-NEXT: process p1 in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: tristate b1 : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process p2 in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: tristate b2 : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 6: true, (r = '1'): true, else false
-- CHECK-NEXT: data: select expr 6: d, else e
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process p3 in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: tristate b3 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: 'U'
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process p4 in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: tristate b4 : type 0, start run, reject 1000000 fs inertial after 1000000 fs, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process p5 in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: tristate b5 : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 23: true, (r = '1'): true, else false
-- CHECK-NEXT: data: select expr 23: d, else 'Z'
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process p6 in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6
-- CHECK-NEXT: item 5: latch state 0 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 34
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 6: tristate b6 : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic]((select expr 34: d, else state 0), e)
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process p7 in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: latch k1 : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 44: true, (r = '1'): true, else false
-- CHECK-NEXT: data: select expr 44: d, else e
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process p8 in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: register k2 : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process p9 in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: latch k3 : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process p10 in block 0 at t.vhd:{{[0-9.]+}}: items 10
-- CHECK-NEXT: item 10: latch k4 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of b1: item 0; resolved
-- CHECK-NEXT: sources of b2: item 1; resolved
-- CHECK-NEXT: sources of b3: item 2; resolved
-- CHECK-NEXT: sources of b4: item 3; resolved
-- CHECK-NEXT: sources of b5: item 4; resolved
-- CHECK-NEXT: sources of b6: item 6; resolved
-- CHECK-NEXT: sources of k1: item 7; resolved
-- CHECK-NEXT: sources of k2: item 8; resolved
-- CHECK-NEXT: sources of k3: item 9; resolved
-- CHECK-NEXT: sources of k4: item 10; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, en, d, e : in std_logic);
end entity;
architecture rtl of top is
  signal b1, b2, b3, b4, b5, b6 : std_logic bus;
  signal k1, k2, k3, k4 : std_logic register;
begin
  p1 : process (all) begin
    if en = '1' then b1 <= d; else b1 <= null; end if;
  end process;
  p2 : process (all) begin
    b2 <= null;
    if en = '1' then b2 <= d; elsif r = '1' then b2 <= e; end if;
  end process;
  p3 : process (all) begin
    b3 <= null;
  end process;
  p4 : process (all) begin
    if en = '1' then b4 <= d after 1 ns; else b4 <= null after 1 ns; end if;
  end process;
  p5 : process (all) begin
    if en = '1' then b5 <= d; elsif r = '1' then b5 <= 'Z'; else b5 <= null; end if;
  end process;
  p6 : process (all)
    variable x : std_logic;
  begin
    if r = '1' then x := d; end if;
    if en = '1' then b6 <= x and e; else b6 <= null; end if;
  end process;
  p7 : process (all) begin
    k1 <= null;
    if en = '1' then k1 <= d; elsif r = '1' then k1 <= e; end if;
  end process;
  p8 : process (c, r) begin
    if r = '1' then
      k2 <= '0';
    elsif rising_edge(c) then
      if en = '1' then k2 <= d; else k2 <= null; end if;
    end if;
  end process;
  p9 : process (all) begin
    if en = '1' then k3 <= d; elsif r = '1' then k3 <= null; end if;
  end process;
  p10 : process (all) begin
    k4 <= null;
  end process;
end architecture;
