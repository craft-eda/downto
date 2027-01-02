-- An edge at which the source does not evaluate a condition of an asynchronous
-- branch has no register, unless no evaluation of it is an error: the item would
-- evaluate it there. A driver that one run gives another delay than the next has no
-- item, also where no single run has both (WS-4, WS-7, LRM 8.4, 10.5.2.2, 10.8).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge gives q(0) another value than the asynchronous branch does whose condition holds
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: q(1) is assigned with different delays
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: q(2) is assigned with different delays
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q(3) : type 1, start run, reject 1000000 fs inertial after 1000000 fs, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (a(2) = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': '0'
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0, process 0, process 1, process 2; elements resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(0) has no item: an edge gives q(0) another value than the asynchronous branch does whose condition holds (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of q(1) has no item: q(1) is assigned with different delays (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of q(2) has no item: q(2) is assigned with different delays (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a : in std_logic_vector(3 downto 0); j : in integer range 0 to 9; c, c2, d, x : in std_logic;
        q : out std_logic_vector(0 to 3));
end entity;
architecture rtl of top is
begin
  process (all) begin
    if rising_edge(c) then q(0) <= '0'; elsif a(j) = '1' then q(0) <= '0'; end if;
  end process;
  process (c, c2) begin
    if rising_edge(c) then q(1) <= d after 1 ns; elsif rising_edge(c2) then q(1) <= x after 2 ns; end if;
  end process;
  process (c, d) begin
    if rising_edge(c) then q(2) <= d after 2 ns; else q(2) <= d after 1 ns; end if;
  end process;
  -- The same with a delay for both, and a condition that has a value for each a.
  process (all) begin
    if rising_edge(c) then q(3) <= '0' after 1 ns; elsif a(2) = '1' then q(3) <= '0' after 1 ns; end if;
  end process;
end architecture;
