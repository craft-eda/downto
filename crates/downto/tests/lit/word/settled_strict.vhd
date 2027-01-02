-- In strict mode a variable that a process reads before it assigns it is an
-- error, and a run with an error has no items. Without it such a process has a
-- warning, as in settled.vhd. Other refusals stay (WS-5, WS-13, decision 0033).
-- RUN: not downto word --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK: not yet emitted: sources of signals (WS-10)
-- CHECK: error[DT0921]: variable v is read before the process assigns it
-- CHECK-NEXT: note: it is assigned here
-- CHECK: warning[DT0714]: the driver of r has no item: r can change in a second run
-- CHECK-NOT: DT09
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b : in std_logic; q, r : out std_logic);
end entity;
architecture rtl of top is
begin
  process (all)
    variable v : std_logic;
  begin
    q <= v;
    v := a;
  end process;
  process (all)
    variable v : std_logic := '0';
  begin
    r <= v;
    v := v xor b;
  end process;
end architecture;
