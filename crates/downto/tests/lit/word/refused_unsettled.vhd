-- An item has the value of its last run for the signals as they are, where the
-- process has that of each run. A process that a second run for the same signals
-- can leave with other values has no items (WS-8, WS-12, LRM 6.4.2.4, 14.7.3.2,
-- 14.7.5.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(0) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(1) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: k can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK-NEXT: without item: k
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(2) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(3) can change in a second run for the same signals, as it depends on v, w from the run before (LRM 6.4.2.4)
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0714]: the driver of q(0) has no item: q(0) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0714]: the driver of q(1) has no item: q(1) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0714]: the driver of k has no item: k can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0714]: the driver of q(2) has no item: q(2) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0714]: the driver of q(3) has no item: q(3) can change in a second run for the same signals, as it depends on v, w from the run before (LRM 6.4.2.4) (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, c, en : in std_logic; q : out std_logic_vector(0 to 3); k : out integer);
end entity;
architecture rtl of top is
begin
  -- The next event on any signal gives the driver what the latch took.
  process (all) variable v : std_logic; begin
    q(0) <= v;
    if en = '1' then v := a; end if;
  end process;
  -- The falling edge does the same.
  process (c) variable v : std_logic; begin
    q(1) <= v;
    if rising_edge(c) then v := a; end if;
  end process;
  process (all) variable v : integer := 0; begin
    if en = '1' then v := v + 1; end if;
    k <= v;
  end process;
  process (all) variable v : std_logic := '0'; begin
    if en = '1' then v := not v; end if;
    q(2) <= v;
  end process;
  -- Two variables that change places.
  process (all) variable v, w, x : std_logic; begin
    if en = '1' then x := v; v := w; w := x; end if;
    q(3) <= v;
  end process;
end architecture;
