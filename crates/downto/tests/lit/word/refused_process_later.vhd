-- What later versions of the stage lower in a process is refused with `unknown`:
-- edges, loops, case statements, calls, processes that wait elsewhere, drivers
-- that are 'Z' in part, and some forms of targets and variables (WS-7 to WS-10,
-- WS-12).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: s(0) can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a loop is not lowered by this version of the stage
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a case statement in a process is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a case statement in a process is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a procedure call is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a call of a function with a body is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(6)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process without a sensitivity list is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(7)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a driver that is 'Z' in part is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(8)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a driver that is 'Z' in part is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(9)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process that declares a subprogram with an assignment to a signal or a call of a procedure is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(11)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a target of this form is not lowered by this version of the stage
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: an index of an alias that is not static is not lowered by this version of the stage
-- CHECK-NEXT: without item: u
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a read of an array of several dimensions that is assigned in parts is not lowered by this version of the stage
-- CHECK-NEXT: without item: m
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(0) has no item: s(0) can keep its value, or a part of it, on a path of the process, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s has no item: a loop is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(3) has no item: a case statement in a process is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(4) has no item: a case statement in a process is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(5) has no item: a procedure call is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(6) has no item: a call of a function with a body is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(7) has no item: a process without a sensitivity list is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(8) has no item: a driver that is 'Z' in part is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(9) has no item: a driver that is 'Z' in part is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(11) has no item: a process that declares a subprogram with an assignment to a signal or a call of a procedure is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of t has no item: a target of this form is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of u has no item: an index of an alias that is not static is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of m has no item: a read of an array of several dimensions that is assigned in parts is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_logic; i : in integer range 0 to 3; v : in std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
  type matrix is array (0 to 1, 0 to 1) of std_logic;
  signal s : std_logic_vector(0 to 12);
  signal t, u : std_logic_vector(3 downto 0);
  signal m : matrix;
  function f(x : std_logic) return std_logic is
  begin
    return not x;
  end function;
  procedure p(signal x : in std_logic; signal y : out std_logic) is
  begin
    y <= x;
  end procedure;
begin
  process (all) begin if rising_edge(c) then s(0) <= a; end if; end process;
  process (all) begin for k in 1 to 2 loop s(k) <= a; end loop; end process;
  process (all) begin
    case i is
      when 0 => s(3) <= a;
      when others => s(3) <= b;
    end case;
  end process;
  process (all) begin with i select s(4) <= a when 0, b when others; end process;
  process (all) begin p(a, s(5)); end process;
  process (all) begin s(6) <= f(a); end process;
  process begin s(7) <= a; wait on a; end process;
  process (all) begin s(8) <= 'Z'; if a = '1' then s(8) <= b; end if; end process;
  process (all)
    variable n : std_logic;
  begin
    n := 'Z';
    if a = '1' then n := b; end if;
    s(9) <= n;
  end process;
  -- The procedure is not called, but its assignment gives the process a driver.
  process (all)
    procedure q is begin s(10) <= a; end procedure;
  begin
    s(11) <= a;
  end process;
  process (all) begin t <= v; t(i downto 0) <= v(i downto 0); end process;
  process (all)
    variable n : std_logic_vector(3 downto 0);
    alias k : std_logic_vector(0 to 3) is n;
  begin
    n := v;
    k(i) := a;
    u <= n;
  end process;
  process (all)
    variable n : matrix;
  begin
    n(0, 0) := a;
    n(0, 1) := a;
    n(1, 0) := b;
    n(1, 1) := b;
    m <= n;
  end process;
end architecture;
