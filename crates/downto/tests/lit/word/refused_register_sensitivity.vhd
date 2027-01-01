-- A process that does not wait for its clock, or for a signal of an asynchronous
-- branch, is refused with `sensitivity`. What the data reads need not be waited for
-- (WS-5, WS-7, WS-12, RTL 6.1.3.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for r
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for a
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for c
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for c
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for r
-- CHECK-NEXT: without item: q(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for c
-- CHECK-NEXT: without item: q(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q(6) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (s = '1'): ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, d), else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0, process 0, process 1, process 2, process 3, process 4, process 5; elements resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of q(0) has no item: the process does not wait for r (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of q(1) has no item: the process does not wait for a (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of q(2) has no item: the process does not wait for c (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of q(3) has no item: the process does not wait for c (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of q(4) has no item: the process does not wait for r (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of q(5) has no item: the process does not wait for c (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, s, a, d : in std_logic; q : out std_logic_vector(0 to 6));
end entity;
architecture rtl of top is
begin
  process (c) begin if r = '1' then q(0) <= '0'; elsif rising_edge(c) then q(0) <= d; end if; end process;
  process (c, r) begin if r = '1' then q(1) <= a; elsif rising_edge(c) then q(1) <= d; end if; end process;
  process (r) begin if r = '1' then q(2) <= '0'; elsif rising_edge(c) then q(2) <= d; end if; end process;
  process begin wait on s; if rising_edge(c) then q(3) <= d; end if; end process;
  process begin
    wait on c until r = '1' or rising_edge(c);
    if r = '1' then q(4) <= '0'; else q(4) <= d; end if;
  end process;
  process begin if rising_edge(c) then q(5) <= d; end if; wait; end process;
  -- It waits for what it needs.
  process (c) begin if rising_edge(c) then if s = '1' then q(6) <= a and d; end if; end if; end process;
end architecture;
