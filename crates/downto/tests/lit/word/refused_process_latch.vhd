-- A process that can leave a driver as it was, or that reads a variable which can
-- have a value from an earlier run, stores a value. A version of the stage with
-- latches and stored variables lowers it (WS-5, WS-8, LRM 10.8).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: q can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: q
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: s can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: r, s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: x is assigned in parts and by an index that is not static, without an assignment to the whole of it before these, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: x(3), x
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: y(1) can keep its value on a path of the process, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: y, y(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: t can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: t, u
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: n can be read before it is assigned, so that it has a value from an earlier run, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: v
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: n can be read before it is assigned, so that it has a value from an earlier run, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: w, z
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q has no item: q can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the drivers of r and other signals have no items: s can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the drivers of x(3) and other signals have no items: x is assigned in parts and by an index that is not static, without an assignment to the whole of it before these, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the drivers of y and other signals have no items: y(1) can keep its value on a path of the process, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the drivers of t and other signals have no items: t can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of v has no item: n can be read before it is assigned, so that it has a value from an earlier run, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the drivers of w and other signals have no items: n can be read before it is assigned, so that it has a value from an earlier run, which is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, en : in std_logic; i : in integer range 0 to 3;
        q, r, s, t, u, v, w : out std_logic; x, y, z : buffer std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
begin
  process (all) begin
    if en = '1' then
      q <= a;
    end if;
  end process;
  process (all) begin
    if en = '1' then
      r <= a;
      s <= b;
    else
      r <= b;
    end if;
  end process;
  process (all) begin
    x(3) <= a;
    x(i) <= b;
  end process;
  process (all) begin
    y <= (others => '0');
    if en = '1' then
      y(1) <= y(1);
    end if;
  end process;
  -- The driver is there, whether or not the assignment is executed.
  process (all) begin
    if false then
      t <= a;
    end if;
    u <= a;
  end process;
  process (all)
    variable n : std_logic;
  begin
    v <= n;
    n := a;
  end process;
  process (all)
    variable n : std_logic_vector(3 downto 0);
  begin
    if en = '1' then
      n := (others => a);
    end if;
    n(0) := b;
    w <= n(0);
    z <= n;
  end process;
end architecture;
