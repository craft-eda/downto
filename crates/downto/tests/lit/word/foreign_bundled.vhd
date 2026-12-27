-- The subprograms of the packages STANDARD, TEXTIO and ENV that are outside VHDL do
-- what the packages say, so a design that calls them has its items (WS-2, LRM 16.3
-- to 16.5).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process statement is not lowered by this version of the stage
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the process has no items: a process statement is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
use std.textio.all;
entity top is
  port (a : in bit);
end entity;
architecture rtl of top is
  signal s, t : bit;
begin
  s <= a;
  t <= a;
  process (a)
    variable v : time;
    variable l : line;
  begin
    v := now;
    write(l, 1);
    writeline(output, l);
  end process;
end architecture;
