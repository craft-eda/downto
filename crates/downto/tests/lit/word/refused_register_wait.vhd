-- A process that waits in more than one place, between other statements, for a
-- time, not at all or for nothing is refused with `wait`. So is one that waits last
-- with a condition and has an effect before (WS-5, WS-7, WS-12, LRM 10.2,
-- 14.7.5.2, RTL 6.1.3.2, 6.1.3.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits in more than one place
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits between other statements
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits between other statements
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits for a time
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits after its other statements, which give q(4) a value in a first run without the condition (LRM 14.7.5.2)
-- CHECK-NEXT: without item: q(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits after its other statements, which give q(5) a value in a first run without the condition (LRM 14.7.5.2)
-- CHECK-NEXT: without item: q(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits for no signal, so it never goes on
-- CHECK-NEXT: without item: q(6)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process does not wait
-- CHECK-NEXT: without item: q(7)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process that can wait in a procedure alone is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(8)
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0707]: the driver of q(0) has no item: the process waits in more than one place (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0707]: the driver of q(1) has no item: the process waits between other statements (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0707]: the driver of q(2) has no item: the process waits between other statements (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0707]: the driver of q(3) has no item: the process waits for a time (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0707]: the driver of q(4) has no item: the process waits after its other statements, which give q(4) a value in a first run without the condition (LRM 14.7.5.2) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0707]: the driver of q(5) has no item: the process waits after its other statements, which give q(5) a value in a first run without the condition (LRM 14.7.5.2) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0707]: the driver of q(6) has no item: the process waits for no signal, so it never goes on (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0707]: the driver of q(7) has no item: the process does not wait (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(8) has no item: a process that can wait in a procedure alone is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, d : in std_logic; q : out std_logic_vector(0 to 8));
end entity;
architecture rtl of top is
  procedure p(signal x : in std_logic) is
  begin
    wait on x;
  end procedure;
begin
  process begin wait until rising_edge(c); q(0) <= d; wait until rising_edge(c); q(0) <= '0'; end process;
  process begin q(1) <= '0'; wait until rising_edge(c); q(1) <= d; end process;
  process begin if r = '1' then wait on c; end if; q(2) <= d; end process;
  process begin wait until rising_edge(c) for 1 ns; q(3) <= d; end process;
  process begin q(4) <= d; wait until rising_edge(c); end process;
  process begin
    if r = '1' then q(5) <= '0'; elsif rising_edge(c) then q(5) <= d; end if;
    wait until r = '0' or rising_edge(c);
  end process;
  process begin wait; q(6) <= d; end process;
  process begin q(7) <= d; end process;
  process begin q(8) <= d; p(c); end process;
end architecture;
