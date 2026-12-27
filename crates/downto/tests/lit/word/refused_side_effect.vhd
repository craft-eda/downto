-- A read of a shared variable is an effect of other processes. Its type is an
-- error here, as LRM 6.4.2.4 asks for a protected one (WS-5, WS-12).
-- RUN: not downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: a shared variable is read
-- CHECK-NEXT: without item: y
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0311]: a shared variable must be of a protected type, and integer is an integer type
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0703]: the driver of y has no item: a shared variable is read (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (y : out integer);
end entity;
architecture rtl of top is
  shared variable v : integer := 0;
begin
  y <= v + 1;
end architecture;
