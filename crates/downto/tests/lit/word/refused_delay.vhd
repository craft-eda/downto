-- A waveform with several elements, a delay that is not static or not legal,
-- and paths with different delays are refused with `delay` (WS-6, WS-12, LRM
-- 10.5.2.1, 10.5.2.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: the waveform has 2 elements
-- CHECK-NEXT: without item: y(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: the delay is not static
-- CHECK-NEXT: without item: y(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: the paths of the assignment have different delays
-- CHECK-NEXT: without item: y(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: the paths of the assignment have different delays
-- CHECK-NEXT: without item: y(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: the pulse rejection limit is greater than the delay, which is an error (LRM 10.5.2.1)
-- CHECK-NEXT: without item: y(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: the delay is negative, which is an error (LRM 10.5.2.2)
-- CHECK-NEXT: without item: y(5)
-- CHECK-NEXT: sources of y: process 0, process 1, process 2, process 3, process 4, process 5; elements resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of y(0) has no item: the waveform has 2 elements (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of y(1) has no item: the delay is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of y(2) has no item: the paths of the assignment have different delays (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of y(3) has no item: the paths of the assignment have different delays (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of y(4) has no item: the pulse rejection limit is greater than the delay, which is an error (LRM 10.5.2.1) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of y(5) has no item: the delay is negative, which is an error (LRM 10.5.2.2) (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_logic; n : in integer range 0 to 3; y : out std_logic_vector(0 to 5));
end entity;
architecture rtl of top is
begin
  y(0) <= a after 1 ns, b after 2 ns;
  y(1) <= a after n * 1 ns;
  y(2) <= a after 1 ns when c = '1' else b after 2 ns;
  y(3) <= a when c = '1' else b after 2 ns;
  y(4) <= reject 3 ns inertial a after 2 ns;
  y(5) <= a after -1 ns;
end architecture;
