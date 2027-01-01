-- A process has a driver for the target of a signal assignment, and for the
-- actual of a signal parameter of mode out or inout, also where no execution
-- reaches the statement. Where the stage cannot name the signal, the process is
-- refused, as it would be if the statement were executed. A force or release
-- is refused there too (WS-2, WS-5, LRM 4.2.2.3, 10.5.2.1, 14.7.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p_target in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the target
-- CHECK-NEXT: process p_out in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know a part of what the call does
-- CHECK-NEXT: process p_inout in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know a part of what the call does
-- CHECK-NEXT: process p_alias in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the target
-- CHECK-NEXT: process p_beside in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the target
-- CHECK-NEXT: without item: v
-- CHECK-NEXT: process p_nested in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the target
-- CHECK-NEXT: process p_nested_call in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know a part of what the call does
-- CHECK-NEXT: process p_named in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of u
-- CHECK-NEXT: without item: u
-- CHECK-NEXT: process p_force in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: without item: u
-- CHECK-NEXT: process p_release in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: without item: u
-- CHECK-NEXT: process p_in in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK-NEXT: process p_unaffected in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK-NEXT: sources of s: unknown; resolved
-- CHECK-NEXT: sources of u: process 7, process 8, process 9, unknown, effective value forced; resolved
-- CHECK-NEXT: sources of v: process 4, unknown; resolved
-- CHECK-NEXT: sources of w: unknown; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the target is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process p_target has no items: the design does not know the target (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the target is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a part of what the call does is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process p_out has no items: the design does not know a part of what the call does (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: a part of what the call does is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a name of the sensitivity list is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a part of what the call does is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process p_inout has no items: the design does not know a part of what the call does (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: a part of what the call does is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the target is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process p_alias has no items: the design does not know the target (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the target is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the target is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process p_beside has no items: the design does not know the target (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the target is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the target is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process p_nested has no items: the design does not know the target (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the target is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a part of what the call does is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process p_nested_call has no items: the design does not know a part of what the call does (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: a part of what the call does is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: process p_named has no items: the design has something it does not know, which can read the activity of u (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: process p_force has no items: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: process p_release has no items: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a name of the sensitivity list is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a part of what the call does is an external name of an alias, which is not followed (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  generic (g : boolean := false);
end entity;
architecture rtl of top is
  signal s, u, v, w : std_logic;
  -- The object that an external name of an alias denotes is not known.
  alias t is s;
  procedure drv (signal q : out std_logic) is begin q <= '0'; end procedure;
  procedure both (signal q : inout std_logic) is begin q <= '0'; end procedure;
  procedure look (signal q : in std_logic) is begin assert q = '1'; end procedure;
begin
  p_target : process (all) begin
    if g then
      <<signal .top.t : std_logic>> <= '0';
    end if;
  end process;
  p_out : process (all) begin
    if g then
      drv(<<signal .top.t : std_logic>>);
    end if;
  end process;
  p_inout : process (all) begin
    if g then
      both(<<signal .top.t : std_logic>>);
    end if;
  end process;
  p_alias : process (all)
    alias e is <<signal .top.t : std_logic>>;
  begin
    if g then
      e <= '0';
    end if;
  end process;
  -- The other target has a value, but the process as a whole is refused.
  p_beside : process (all) begin
    v <= w;
    if g then
      <<signal .top.t : std_logic>> <= '0';
    end if;
  end process;
  p_nested : process (all) begin
    if not g then
      null;
    elsif w = '1' then
      case w is
        when '1' =>
          for i in 0 to 1 loop
            if w = '0' then
              <<signal .top.t : std_logic>> <= '0';
            end if;
          end loop;
        when others => null;
      end case;
    end if;
  end process;
  p_nested_call : process (all) begin
    if g then
      case w is
        when '1' =>
          while w = '1' loop
            drv(<<signal .top.t : std_logic>>);
          end loop;
        when others => null;
      end case;
    end if;
  end process;
  p_named : process (all) begin
    if g then
      drv(u);
    end if;
  end process;
  p_force : process (all) begin
    if g then
      u <= force '1';
    end if;
  end process;
  p_release : process (all) begin
    if g then
      u <= release;
    end if;
  end process;
  -- These have no driver.
  p_in : process (all) begin
    if g then
      look(<<signal .top.t : std_logic>>);
    end if;
  end process;
  p_unaffected : process (all) begin
    if g then
      u <= unaffected;
    end if;
  end process;
end architecture;
