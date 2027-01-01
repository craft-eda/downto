-- A driver that is off before the first wait of a process: a signal of kind register
-- keeps its value from the start, and the form is that of a process that has no such
-- run. A bus signal is without a source then, which no item shows. A process that waits
-- first starts with the driver on, with its initial value (WS-4, WS-10, LRM 14.7.5.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process l1 in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: latch k1 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process l3 in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register k3 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process l4 in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits after its other statements, which give b1 a value in a first run without the condition (LRM 14.7.5.2)
-- CHECK-NEXT: without item: b1
-- CHECK-NEXT: process l7 in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: tristate b3 : type 0, start wait on en, d, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process l8 in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: latch k5 : type 0, start wait on en, d, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process l9 in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: tristate b4 : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: sources of b1: process 2; resolved
-- CHECK-NEXT: sources of b3: item 2; resolved
-- CHECK-NEXT: sources of b4: item 4; resolved
-- CHECK-NEXT: sources of k1: item 0; resolved
-- CHECK-NEXT: sources of k3: item 1; resolved
-- CHECK-NEXT: sources of k5: item 3; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0707]: process l4 has no items: the process waits after its other statements, which give b1 a value in a first run without the condition (LRM 14.7.5.2) (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is port (c, en, d, e : in std_logic); end entity;
architecture rtl of top is
  signal b1, b3, b4 : std_logic bus;
  signal k1, k3, k5 : std_logic register;
begin
  l1 : process begin k1 <= null; wait until rising_edge(c); end process;
  l3 : process begin if rising_edge(c) then k3 <= d; else k3 <= null; end if; wait until rising_edge(c); end process;
  l4 : process begin b1 <= null; wait until rising_edge(c); end process;
  l7 : process begin wait on en, d; if en = '1' then b3 <= d; else b3 <= null; end if; end process;
  l8 : process begin wait on en, d; if en = '1' then k5 <= d; else k5 <= null; end if; end process;
  l9 : process begin if en = '1' then b4 <= d; else b4 <= null; end if; wait on en, d; end process;
end architecture;
