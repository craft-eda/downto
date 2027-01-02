-- The subprograms of the packages STANDARD, TEXTIO and ENV that are outside VHDL do
-- what the packages say, so a design that calls them has its items (WS-2, LRM 16.3
-- to 16.5). The process that calls them has none.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: std.textio.write[std.textio.line, std.standard.integer, std.textio.side, std.standard.integer] has no body in VHDL
-- CHECK-NEXT: sources of s: item 0; unresolved
-- CHECK-NEXT: sources of t: item 1; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the process has no items: std.textio.write[std.textio.line, std.standard.integer, std.textio.side, std.standard.integer] has no body in VHDL (in work.top(rtl))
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
