-- A part of a process that the design does not know refuses it with `unknown`,
-- and the warning cites the diagnostic that explains it. As it can read the
-- activity of the signals of the unit, their drivers are refused too (WS-2,
-- WS-12, DS-12).
-- RUN: not downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know what the assignment does
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of z
-- CHECK-NEXT: without item: z
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the process has no items: the design does not know what the assignment does (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0206: missing is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: missing is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of z has no item: the design has something it does not know, which can read the activity of z (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b : in std_logic; y, z : out std_logic);
end entity;
architecture rtl of top is
begin
  y <= a and missing;
  z <= b;
end architecture;
