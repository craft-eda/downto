-- What a register does not store or drive has the reason of the construct: a 'Z',
-- different delays, an attribute that is no edge, a value of another type (WS-7,
-- WS-12, LRM 16.2.4, RTL 6.3.1, 8.6.6).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (stored_off) at t.vhd:{{[0-9.]+}}: q(0) stores 'Z', which a register does not drive
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (stored_off) at t.vhd:{{[0-9.]+}}: q(1 to 2) stores 'Z', which a register does not drive
-- CHECK-NEXT: without item: q(1 to 2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: q(3) is assigned with different delays
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: q(4) is assigned with different delays
-- CHECK-NEXT: without item: q(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the attribute last_value reads an earlier value outside an edge
-- CHECK-NEXT: without item: q(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the attribute last_event reads the time, the activity or a driver
-- CHECK-NEXT: without item: q(6)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the process waits for the attribute transaction
-- CHECK-NEXT: without item: q(7)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the process waits for the attribute stable
-- CHECK-NEXT: without item: q(8)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a register or latch would store a physical or floating-point value
-- CHECK-NEXT: without item: x
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the function now reads the time
-- CHECK-NEXT: without item: q(9)
-- CHECK-NEXT: sources of q: process 0, process 1, process 2, process 3, process 4, process 5, process 6, process 7, process 9; elements resolved
-- CHECK-NEXT: sources of x: process 8; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0716]: the driver of q(0) has no item: q(0) stores 'Z', which a register does not drive (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0716]: the driver of q(1 to 2) has no item: q(1 to 2) stores 'Z', which a register does not drive (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of q(3) has no item: q(3) is assigned with different delays (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of q(4) has no item: q(4) is assigned with different delays (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of q(5) has no item: the attribute last_value reads an earlier value outside an edge (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of q(6) has no item: the attribute last_event reads the time, the activity or a driver (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of q(7) has no item: the process waits for the attribute transaction (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of q(8) has no item: the process waits for the attribute stable (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of x has no item: a register or latch would store a physical or floating-point value (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of q(9) has no item: the function now reads the time (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, en, d : in std_logic; q : out std_logic_vector(0 to 9); x : out real);
end entity;
architecture rtl of top is
begin
  process (c) begin if rising_edge(c) then if en = '1' then q(0) <= d; else q(0) <= 'Z'; end if; end if; end process;
  process (c, r) begin if r = '1' then q(1 to 2) <= "0Z"; elsif rising_edge(c) then q(1 to 2) <= d & d; end if; end process;
  process (c, r) begin if r = '1' then q(3) <= '0'; elsif rising_edge(c) then q(3) <= d after 1 ns; end if; end process;
  process (c, r) begin
    if r = '1' then q(4) <= '0' after 2 ns; elsif rising_edge(c) then q(4) <= d after 1 ns; end if;
  end process;
  process (c) begin if rising_edge(c) then q(5) <= c'last_value; end if; end process;
  process (c) begin if rising_edge(c) and c'last_event > 1 ns then q(6) <= d; end if; end process;
  process begin wait on c'transaction; if rising_edge(c) then q(7) <= d; end if; end process;
  process begin wait on c'stable; if rising_edge(c) then q(8) <= d; end if; end process;
  process (c) begin if rising_edge(c) then x <= 1.0; end if; end process;
  process (c) begin if rising_edge(c) then assert now > 1 ns; q(9) <= d; end if; end process;
end architecture;
