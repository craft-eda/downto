-- A level in the condition of a wait statement is the enable of what the process
-- assigns, with all of what it reads in the list. Before the first wait statement
-- it assigns nothing (WS-7, WS-8, LRM 10.2, 14.7.5.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: latch q(0) : type 2, start wait on a, c, en, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: ((c = '1') and (en = '1'))
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: latch q(1) : type 2, start wait on a, c, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (c = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: latch q(2) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (c = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits after its other statements, which give q(3) a value in a first run without the condition (LRM 14.7.5.2)
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, process 3; elements resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0707]: the driver of q(3) has no item: the process waits after its other statements, which give q(3) a value in a first run without the condition (LRM 14.7.5.2) (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, c, en : in std_logic; q : out std_logic_vector(0 to 3));
end entity;
architecture rtl of top is
begin
  process begin wait on a, c, en until c = '1' and en = '1'; q(0) <= a; end process;
  process begin wait on a, c; if c = '1' then q(1) <= a; end if; end process;
  process begin if c = '1' then q(2) <= a; end if; wait on a, c; end process;
  -- The first run comes before the condition is looked at.
  process begin q(3) <= a; wait on a, c until c = '1'; end process;
end architecture;
