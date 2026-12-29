-- A case statement that turns a driver off gives it an enable that no expression of the
-- source has. A design unit that has no type BOOLEAN of its own has none for it, so the
-- process is refused (WS-9, WS-10, WS-12).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a condition that a case statement makes in a design unit without the type BOOLEAN is not lowered by this version of the stage
-- CHECK-NEXT: without item: b
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of b has no item: a condition that a case statement makes in a design unit without the type BOOLEAN is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (d : in std_logic; s : in bit);
end entity;
architecture rtl of top is
  signal b : std_logic bus;
begin
  process (all) begin
    case s is
      when '0' => b <= d;
      when others => b <= null;
    end case;
  end process;
end architecture;
