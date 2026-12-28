-- A register that keeps its value, or a part of it, without an edge under a level
-- that no branch covers is also a latch, and a variable that an edge stores is a
-- state. Both are refused with `unknown` (WS-5, WS-8, WS-12).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: n(0 downto 0) can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: n, n(3 downto 1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: m can keep a part of its value without an edge, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: m
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: q(0) can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: v can be read before it is assigned, so that it has a value from an earlier run, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: s can keep its value on a path of the process, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a case statement in a process is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the drivers of n and other signals have no items: n(0 downto 0) can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of m has no item: m can keep a part of its value without an edge, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(0) has no item: q(0) can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(1) has no item: v can be read before it is assigned, so that it has a value from an earlier run, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s has no item: s can keep its value on a path of the process, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(2) has no item: a case statement in a process is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, en, d : in std_logic; i : in integer range 0 to 3; q : out std_logic_vector(0 to 3));
end entity;
architecture rtl of top is
  signal n, m, k : std_logic_vector(3 downto 0);
  signal s : std_logic;
begin
  -- Element 0 is set by a level and by no edge.
  process (c, r) begin
    if r = '1' then n <= "0000"; elsif rising_edge(c) then n(3 downto 1) <= n(2 downto 0); end if;
  end process;
  process (c, r) begin if r = '1' then m(i) <= '0'; elsif rising_edge(c) then m <= n; end if; end process;
  -- An event on `en` alone is no edge, but causes a run.
  process begin wait until c = '1' and en = '1'; q(0) <= d; end process;
  process (c)
    variable v : std_logic;
  begin
    if rising_edge(c) then q(1) <= v; v := d; end if;
  end process;
  -- The value of the own signal in an asynchronous branch.
  process (all) begin if r = '1' then s <= s; elsif rising_edge(c) then s <= d; end if; end process;
  process (c) begin if rising_edge(c) then case d is when '1' => q(2) <= '0'; when others => null; end case; end if; end process;
end architecture;
