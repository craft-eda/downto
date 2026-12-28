-- What a later version of the stage lowers is refused with `unknown`: concurrent
-- calls, a target that keeps its value, guards, calls of functions with a
-- body, an index of the target of a concurrent assignment that is not static, and
-- a driver that is 'Z' in part. An edge or an attribute that no version lowers in
-- its place has the reason of that (WS-6 to WS-10, WS-12).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: u(1) can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(0), u(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a concurrent procedure call is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK-NEXT: left out: assertion at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the target keeps its value where no condition of the assignment holds, which this version of the stage does not lower
-- CHECK-NEXT: without item: s(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the target keeps its value where the waveform is unaffected, which this version of the stage does not lower
-- CHECK-NEXT: without item: s(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the target keeps its value where the waveform is unaffected, which this version of the stage does not lower
-- CHECK-NEXT: without item: s(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: s(5) is assigned without an edge on every path, and another value with one
-- CHECK-NEXT: without item: s(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an event is used without the level that the signal has after it, which gives an edge its direction
-- CHECK-NEXT: without item: s(6)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the attribute last_value reads an earlier value outside an edge
-- CHECK-NEXT: without item: s(7)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a call of a function with a body is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(8)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a target with an index that is not static is not lowered by this version of the stage
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a driver that is 'Z' in part is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(9)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a driver that is 'Z' in part is not lowered by this version of the stage
-- CHECK-NEXT: without item: u(2 to 3)
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the target keeps its value where no condition of the assignment holds, which this version of the stage does not lower
-- CHECK-NEXT: without item: s(10)
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a read of the implicit signal GUARD is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(11)
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the drivers of s(0) and other signals have no items: u(1) can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(1) has no item: a concurrent procedure call is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(2) has no item: the target keeps its value where no condition of the assignment holds, which this version of the stage does not lower (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(3) has no item: the target keeps its value where the waveform is unaffected, which this version of the stage does not lower (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(4) has no item: the target keeps its value where the waveform is unaffected, which this version of the stage does not lower (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of s(5) has no item: s(5) is assigned without an edge on every path, and another value with one (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of s(6) has no item: an event is used without the level that the signal has after it, which gives an edge its direction (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of s(7) has no item: the attribute last_value reads an earlier value outside an edge (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(8) has no item: a call of a function with a body is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of t has no item: a target with an index that is not static is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(9) has no item: a driver that is 'Z' in part is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of u(2 to 3) has no item: a driver that is 'Z' in part is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(10) has no item: the target keeps its value where no condition of the assignment holds, which this version of the stage does not lower (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(11) has no item: a read of the implicit signal GUARD is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_logic; i : in integer range 0 to 3; v : in std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
  function f(x : std_logic) return std_logic is
  begin
    return not x;
  end function;
  procedure p(signal x : in std_logic; signal y : out std_logic) is
  begin
    y <= x;
  end procedure;
  signal s : std_logic_vector(0 to 13);
  signal t, u : std_logic_vector(0 to 3);
begin
  process (a) begin s(0) <= a; if a then u(1) <= b; end if; end process;
  p(a, s(1));
  assert a = '1' report "a";
  s(2) <= a when c = '1';
  s(3) <= a when c = '1' else unaffected;
  with v select s(4) <= a when "0000", unaffected when others;
  s(5) <= a when rising_edge(c) else b;
  s(6) <= a when c'event else b;
  s(7) <= c'last_value;
  s(8) <= f(a);
  t(i) <= a;
  s(9) <= a when c = '1' else 'Z';
  u(2 to 3) <= "Z0";
  g : block (c = '1') begin
    s(10) <= guarded a;
    s(11) <= '1' when guard else '0';
  end block;
end architecture;
