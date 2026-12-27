-- What a file has to give changes without an event, and other processes read it too,
-- so a driver whose value depends on one has no item (WS-12, LRM 5.5.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: an access value, a file or a protected object is read
-- CHECK-NEXT: without item: b
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0703]: the driver of b has no item: an access value, a file or a protected object is read (in work.top(rtl))
-- FILE: t.vhd
use std.textio.all;
entity top is
  port (b : out boolean);
end entity;
architecture rtl of top is
begin
  b <= endfile(input);
end architecture;
