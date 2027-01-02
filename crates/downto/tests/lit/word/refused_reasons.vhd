-- The reasons `postponed`, `foreign`, `attribute` and `type`. Of
-- several reasons for one process the first in the list is given (WS-5, WS-12).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (postponed) at t.vhd:{{[0-9.]+}}: the process is postponed, and runs in the last delta cycle of a time alone (LRM 11.3, 14.7.5.3)
-- CHECK-NEXT: without item: y(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: work.top(rtl).f[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic] has no body in VHDL
-- CHECK-NEXT: without item: y(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the attribute stable reads the time, the activity or a driver
-- CHECK-NEXT: without item: y(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the function now reads the time
-- CHECK-NEXT: without item: y(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the attribute delayed reads the time, the activity or a driver
-- CHECK-NEXT: without item: y(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: y(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: r
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (postponed) at t.vhd:{{[0-9.]+}}: the process is postponed, and runs in the last delta cycle of a time alone (LRM 11.3, 14.7.5.3)
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: sources of y: process 0, process 1, process 2, process 3, process 4, process 5; elements resolved
-- CHECK-NEXT: sources of r: process 6; unresolved
-- CHECK-NEXT: sources of t: process 7; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0701]: the driver of y(0) has no item: the process is postponed, and runs in the last delta cycle of a time alone (LRM 11.3, 14.7.5.3) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the driver of y(1) has no item: work.top(rtl).f[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic] has no body in VHDL (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of y(2) has no item: the attribute stable reads the time, the activity or a driver (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of y(3) has no item: the function now reads the time (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of y(4) has no item: the attribute delayed reads the time, the activity or a driver (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of y(5) has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of r has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0701]: the driver of t has no item: the process is postponed, and runs in the last delta cycle of a time alone (LRM 11.3, 14.7.5.3) (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_logic; y : out std_logic_vector(0 to 5));
end entity;
architecture rtl of top is
  function f(x : std_logic) return std_logic;
  attribute foreign of f : function is "f";
  function f(x : std_logic) return std_logic is begin return x; end function;
  signal r : real;
  signal t : time;
begin
  postponed y(0) <= a;
  y(1) <= f(a);
  y(2) <= a when c'stable(1 ns) else b;
  y(3) <= a when now > 1 ns else b;
  y(4) <= c'delayed;
  y(5) <= a when r > 0.5 else b;
  r <= 2.0 * r;
  postponed t <= t after 1 ns, now after 2 ns;
end architecture;
