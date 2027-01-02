-- What a register or latch would store as 'Z' is refused with `stored_off`, also in some
-- elements alone. Paths with different delays are refused with `delay`, and a postponed
-- process with `postponed`. A 'Z' in elements that an index which is not static chooses
-- is refused with `unknown`: which elements are off is not known before the design runs
-- (WS-8, WS-10, WS-15).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (stored_off) at t.vhd:{{[0-9.]+}}: s(0) stores 'Z', which a register does not drive
-- CHECK-NEXT: without item: s(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (stored_off) at t.vhd:{{[0-9.]+}}: s(1) stores 'Z', which a latch does not drive
-- CHECK-NEXT: without item: s(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (stored_off) at t.vhd:{{[0-9.]+}}: s(2) stores 'Z', which a latch does not drive
-- CHECK-NEXT: without item: s(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: s(3) is assigned with different delays
-- CHECK-NEXT: without item: s(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (postponed) at t.vhd:{{[0-9.]+}}: the process is postponed, and runs in the last delta cycle of a time alone (LRM 11.3, 14.7.5.3)
-- CHECK-NEXT: without item: s(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a driver that is 'Z' in elements that an index which is not static chooses, or in a value of another such form, is not lowered by this version of the stage
-- CHECK-NEXT: without item: v
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a driver that is 'Z' in elements that an index which is not static chooses, or in a value of another such form, is not lowered by this version of the stage
-- CHECK-NEXT: without item: w
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (stored_off) at t.vhd:{{[0-9.]+}}: x stores 'Z', which a register does not drive
-- CHECK-NEXT: without item: x
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a driver that is 'Z' in elements that an index which is not static chooses, or in a value of another such form, is not lowered by this version of the stage
-- CHECK-NEXT: without item: y
-- CHECK-NEXT: sources of s: process 0, process 1, process 2, process 3, process 4; elements resolved
-- CHECK-NEXT: sources of v: process 5; elements resolved
-- CHECK-NEXT: sources of w: process 6; elements resolved
-- CHECK-NEXT: sources of x: process 7; elements resolved
-- CHECK-NEXT: sources of y: process 8; elements resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0716]: the driver of s(0) has no item: s(0) stores 'Z', which a register does not drive (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0716]: the driver of s(1) has no item: s(1) stores 'Z', which a latch does not drive (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0716]: the driver of s(2) has no item: s(2) stores 'Z', which a latch does not drive (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of s(3) has no item: s(3) is assigned with different delays (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0701]: the driver of s(4) has no item: the process is postponed, and runs in the last delta cycle of a time alone (LRM 11.3, 14.7.5.3) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of v has no item: a driver that is 'Z' in elements that an index which is not static chooses, or in a value of another such form, is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of w has no item: a driver that is 'Z' in elements that an index which is not static chooses, or in a value of another such form, is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0716]: the driver of x has no item: x stores 'Z', which a register does not drive (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y has no item: a driver that is 'Z' in elements that an index which is not static chooses, or in a value of another such form, is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (
    c, a, en : in std_logic;
    d : in std_logic_vector(3 downto 0);
    i : in integer range 0 to 3;
    s : out std_logic_vector(0 to 5);
    v, w, x, y : out std_logic_vector(3 downto 0)
  );
end entity;
architecture rtl of top is
  constant none : std_logic_vector(3 downto 0) := "ZZZZ";
begin
  process (c) begin
    if rising_edge(c) then
      if en = '1' then s(0) <= a; else s(0) <= 'Z'; end if;
    end if;
  end process;
  process (all) begin
    if en = '1' then s(1) <= 'Z'; end if;
  end process;
  s(2) <= a when en = '1' else 'Z' when d(0) = '1' else unaffected;
  s(3) <= a after 1 ns when en = '1' else 'Z';
  postponed s(4) <= a when en = '1' else 'Z';
  process (all) begin
    v <= d;
    v(i) <= 'Z';
  end process;
  process (all) begin
    w <= (others => 'Z');
    w(i) <= a;
  end process;
  process (c) begin
    if rising_edge(c) then
      x <= none(3 downto 2) & d(1 downto 0);
    end if;
  end process;
  process (all)
    variable n : std_logic_vector(3 downto 0);
  begin
    n := d;
    if en = '1' then n(3) := 'Z'; end if;
    y <= n(2 downto 0) & n(i);
  end process;
end architecture;
