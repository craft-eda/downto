-- A variable that one clock stores and another one reads has the new value in the
-- same cycle in the source and a cycle later as a state, and so has a driver that
-- needs a state of an edge and signals at once. 'Z' is no value to store. A
-- process that stores has to wait for all that it reads (WS-8, WS-9, WS-12, LRM
-- 10.2, 14.7.3.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: q(0) gets a value from edges that occur in one cycle that no order of clock branches gives
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (state_mix) at t.vhd:{{[0-9.]+}}: q(1) depends outside an edge on a variable that an edge stores and on what is present, so that it changes at the edge and between edges
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (state_mix) at t.vhd:{{[0-9.]+}}: q(5) depends outside an edge on a variable that an edge stores and on what is present, so that it changes at the edge and between edges
-- CHECK-NEXT: without item: q(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (stored_off) at t.vhd:{{[0-9.]+}}: q(2) stores 'Z', which a latch does not drive
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (stored_off) at t.vhd:{{[0-9.]+}}: q(3) stores 'Z', which a latch does not drive
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for a
-- CHECK-NEXT: without item: q(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: r
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a register or latch would store a physical or floating-point value
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: sources of q: process 0, process 1, process 2, process 3, process 4, process 5; elements resolved
-- CHECK-NEXT: sources of r: process 6; unresolved
-- CHECK-NEXT: sources of t: process 7; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(0) has no item: q(0) gets a value from edges that occur in one cycle that no order of clock branches gives (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0715]: the driver of q(1) has no item: q(1) depends outside an edge on a variable that an edge stores and on what is present, so that it changes at the edge and between edges (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0715]: the driver of q(5) has no item: q(5) depends outside an edge on a variable that an edge stores and on what is present, so that it changes at the edge and between edges (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0716]: the driver of q(2) has no item: q(2) stores 'Z', which a latch does not drive (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0716]: the driver of q(3) has no item: q(3) stores 'Z', which a latch does not drive (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of q(4) has no item: the process does not wait for a (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of r has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of t has no item: a register or latch would store a physical or floating-point value (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c, d, en : in std_logic; q : out std_logic_vector(0 to 5); r : out real; t : out time);
end entity;
architecture rtl of top is
begin
  process (c, d) variable v : std_logic; begin
    if rising_edge(c) then v := a; end if;
    if rising_edge(d) then q(0) <= v; end if;
  end process;
  process (all) variable v : std_logic; begin
    if rising_edge(c) then v := a; end if;
    q(1) <= v and b;
  end process;
  -- The same under a condition, as in an asynchronous branch.
  process (all) variable v : std_logic; begin
    if rising_edge(c) then v := a; end if;
    if en = '1' then q(5) <= v and b; elsif rising_edge(c) then q(5) <= d; end if;
  end process;
  process (all) variable v : std_logic; begin
    if en = '1' then v := 'Z'; end if;
    q(2) <= v;
  end process;
  process (all) begin
    if en = '1' then q(3) <= 'Z'; end if;
  end process;
  process (en) variable v : std_logic; begin
    if en = '1' then v := a; end if;
    q(4) <= v;
  end process;
  process (all) variable v : real; begin
    if en = '1' then v := 1.0; end if;
    r <= v;
  end process;
  process (all) begin
    if en = '1' then t <= 1 ns; end if;
  end process;
end architecture;
