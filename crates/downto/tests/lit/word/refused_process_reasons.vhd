-- The other reasons against items for a process, also where only an assertion or
-- a variable has the construct (WS-5, WS-12).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (postponed) at t.vhd:{{[0-9.]+}}: the process is postponed, and runs in the last delta cycle of a time alone (LRM 11.3, 14.7.5.3)
-- CHECK-NEXT: without item: g
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the attribute delayed reads the time, the activity or a driver
-- CHECK-NEXT: without item: h
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the function now reads the time
-- CHECK-NEXT: without item: j
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: an access value, a file or a protected object is read
-- CHECK-NEXT: without item: k
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: l
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: z
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: without item: m
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of watched
-- CHECK-NEXT: without item: watched
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for a
-- CHECK-NEXT: without item: n
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: the delay is not static
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: sources of g: process 0; resolved
-- CHECK-NEXT: sources of h: process 1; resolved
-- CHECK-NEXT: sources of j: process 2; resolved
-- CHECK-NEXT: sources of k: process 3; resolved
-- CHECK-NEXT: sources of l: process 4; resolved
-- CHECK-NEXT: sources of m: process 6, driving value forced; resolved
-- CHECK-NEXT: sources of n: process 8; resolved
-- CHECK-NEXT: sources of o: process 9; resolved
-- CHECK-NEXT: sources of z: process 5; unresolved
-- CHECK-NEXT: sources of watched: process 7; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0701]: the driver of g has no item: the process is postponed, and runs in the last delta cycle of a time alone (LRM 11.3, 14.7.5.3) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of h has no item: the attribute delayed reads the time, the activity or a driver (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of j has no item: the function now reads the time (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0703]: the driver of k has no item: an access value, a file or a protected object is read (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of l has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of z has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: the driver of m has no item: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of watched has no item: the design reads the activity of watched (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of n has no item: the process does not wait for a (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of o has no item: the delay is not static (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b : in std_logic; i : in integer; g, h, j, k, l, m, n, o : out std_logic;
        z : out integer);
end entity;
architecture rtl of top is
  type link is access integer;
  signal watched : std_logic;
begin
  postponed process (all) begin g <= a; end process;
  process (all) begin h <= a'delayed; end process;
  process (all) begin assert now < 1 us; j <= a; end process;
  process (all)
    variable x : link;
  begin
    x := null;
    k <= a;
  end process;
  process (all)
    variable x : real;
  begin
    x := real(i);
    if x > 1.0 then l <= a; else l <= b; end if;
  end process;
  process (all)
    variable x : real;
  begin
    x := 1.0;
    if a = '1' then x := 2.0; end if;
    z <= integer(x);
  end process;
  process (all) begin m <= a; m <= force b; end process;
  process (all) begin watched <= a; end process;
  process (watched'transaction) begin n <= a; end process;
  process (all) begin o <= a after i * 1 ns; end process;
end architecture;
