-- A process that does not wait for a signal its results read keeps an old value
-- where an item would not. It is refused with the names of all of them (WS-5,
-- WS-12, LRM 11.3, RTL 6.2.1.1, 6.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for b
-- CHECK-NEXT: without item: q
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for c, b
-- CHECK-NEXT: without item: r
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for b
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for v
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for i
-- CHECK-NEXT: without item: u
-- CHECK-NEXT: sources of q: process 0; resolved
-- CHECK-NEXT: sources of r: process 1; resolved
-- CHECK-NEXT: sources of s: process 2; resolved
-- CHECK-NEXT: sources of t: process 3; resolved
-- CHECK-NEXT: sources of u: process 4; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of q has no item: the process does not wait for b (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of r has no item: the process does not wait for c, b (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of s has no item: the process does not wait for b (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of t has no item: the process does not wait for v (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of u has no item: the process does not wait for i (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_logic; i : in integer range 0 to 1; v : in std_logic_vector(1 downto 0);
        q, r, s, t, u : out std_logic);
end entity;
architecture rtl of top is
begin
  process (a) begin
    q <= a and b;
  end process;
  process (a) begin
    if c = '1' then
      r <= a;
    else
      r <= b;
    end if;
  end process;
  process (a)
    variable n : std_logic;
  begin
    n := b;
    s <= n;
  end process;
  process (v(1), i) begin
    t <= v(i);
  end process;
  process (v) begin
    u <= v(i);
  end process;
end architecture;
