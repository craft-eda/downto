-- Guards and null that are refused: a guard whose edge drives a signal of kind bus or
-- with several sources, an event or an edge function in a guard, an edge of the
-- assignment next to one of its guard, a disconnection time, a delay where null keeps
-- the value, null behind an edge or in a latch for a signal that does not keep its
-- value, and what a later version lowers (WS-10, WS-12).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (stored_off) at t.vhd:{{[0-9.]+}}: an edge decides whether the driver of b3 is off
-- CHECK-NEXT: without item: b3
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (stored_off) at t.vhd:{{[0-9.]+}}: the driver of b4 is off on one path of the process and keeps what it has on another one
-- CHECK-NEXT: without item: b4
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (state_mix) at t.vhd:{{[0-9.]+}}: b5 depends outside an edge on a variable that an edge stores and on what is present, so that it changes at the edge and between edges
-- CHECK-NEXT: without item: b5
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a driver that is turned off in part, next to or by an index that is not static, is not lowered by this version of the stage
-- CHECK-NEXT: without item: vk, vk(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a driver that is off in some elements is not lowered by this version of the stage
-- CHECK-NEXT: without item: vn
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: the guard has an edge, so that the driver of b1 is on for one cycle alone, and the signal does not keep its value by itself
-- CHECK-NEXT: without item: b1
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: the guard has an edge, so that the driver of k1 is on for one cycle alone, and the signal does not keep its value by itself
-- CHECK-NEXT: without item: k1
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: the guard has an edge, so that the driver of k1 is on for one cycle alone, and the signal does not keep its value by itself
-- CHECK-NEXT: without item: k1
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: the assignment has an edge of its own, and its guard has one, after which GUARD can stay TRUE, so that another edge of the guard does not run it (LRM 11.6, 14.7.4)
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a guard condition with an edge that a process reads is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 2 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: the guard condition has an edge by an event, a last value or an edge function, so that GUARD keeps the value of the edge until a signal of the condition is next active (LRM 14.7.4, 16.2.4)
-- CHECK-NEXT: without item: k2
-- CHECK-NEXT: process in block 2 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: the guard condition has an edge by an event, a last value or an edge function, so that GUARD keeps the value of the edge until a signal of the condition is next active (LRM 14.7.4, 16.2.4)
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: process in block 3 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: the guard condition has an edge by an event, a last value or an edge function, so that GUARD keeps the value of the edge until a signal of the condition is next active (LRM 14.7.4, 16.2.4)
-- CHECK-NEXT: without item: k3
-- CHECK-NEXT: process in block 4 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: the guard condition has an edge by an event, a last value or an edge function, so that GUARD keeps the value of the edge until a signal of the condition is next active (LRM 14.7.4, 16.2.4)
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process in block 5 at t.vhd:{{[0-9.]+}}: refused (disconnection) at t.vhd:{{[0-9.]+}}: the driver is disconnected 2000000 fs after the guard becomes false (LRM 7.4, 11.6)
-- CHECK-NEXT: without item: t1
-- CHECK-NEXT: process in block 5 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: t2 is assigned with different delays
-- CHECK-NEXT: without item: t2
-- CHECK-NEXT: process in block 5 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: k4 keeps its value while its driver is off, which can remove a value that is still to come after a delay (LRM 10.5.2.2, 14.7.3.2)
-- CHECK-NEXT: without item: k4
-- CHECK-NEXT: process in block 5 at t.vhd:{{[0-9.]+}}: refused (stored_off) at t.vhd:{{[0-9.]+}}: the driver of b2 is off on one path of the process and keeps what it has on another one
-- CHECK-NEXT: without item: b2
-- CHECK-NEXT: process in block 5 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a driver that is turned off in part, next to or by an index that is not static, is not lowered by this version of the stage
-- CHECK-NEXT: without item: vb
-- CHECK-NEXT: process in block 5 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process that waits for the signal GUARD before its first run is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(4)
-- CHECK-NEXT: process in block 5 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge is of something else than a scalar signal of type BIT, BOOLEAN or STD_ULOGIC with a static name
-- CHECK-NEXT: without item: q(5)
-- CHECK-NEXT: process in block 6 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a call of a subprogram in a guard condition is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(6)
-- CHECK-NEXT: process in block 7 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for en
-- CHECK-NEXT: without item: kf1
-- CHECK-NEXT: process in block 8 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for en
-- CHECK-NEXT: without item: kf2
-- CHECK-NEXT: sources of q: process 8, process 9, process 11, process 13, process 19, process 20, process 21; elements resolved
-- CHECK-NEXT: sources of kf1: process 22; resolved
-- CHECK-NEXT: sources of kf2: process 23; resolved
-- CHECK-NEXT: sources of b1: process 5; resolved
-- CHECK-NEXT: sources of b2: process 17; resolved
-- CHECK-NEXT: sources of b3: process 0; resolved
-- CHECK-NEXT: sources of b4: process 1; resolved
-- CHECK-NEXT: sources of b5: process 2; resolved
-- CHECK-NEXT: sources of k1: process 6, process 7; resolved
-- CHECK-NEXT: sources of k2: process 10; resolved
-- CHECK-NEXT: sources of k3: process 12; resolved
-- CHECK-NEXT: sources of k4: process 16; resolved
-- CHECK-NEXT: sources of vb: process 18; elements resolved
-- CHECK-NEXT: sources of vk: process 3; elements resolved
-- CHECK-NEXT: sources of vn: process 4; elements resolved
-- CHECK-NEXT: sources of t1: process 14; resolved
-- CHECK-NEXT: sources of t2: process 15; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of b1 has no item: the guard has an edge, so that the driver of b1 is on for one cycle alone, and the signal does not keep its value by itself (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of k1 has no item: the guard has an edge, so that the driver of k1 is on for one cycle alone, and the signal does not keep its value by itself (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of k1 has no item: the guard has an edge, so that the driver of k1 is on for one cycle alone, and the signal does not keep its value by itself (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(0) has no item: the assignment has an edge of its own, and its guard has one, after which GUARD can stay TRUE, so that another edge of the guard does not run it (LRM 11.6, 14.7.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(1) has no item: a guard condition with an edge that a process reads is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of k2 has no item: the guard condition has an edge by an event, a last value or an edge function, so that GUARD keeps the value of the edge until a signal of the condition is next active (LRM 14.7.4, 16.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(2) has no item: the guard condition has an edge by an event, a last value or an edge function, so that GUARD keeps the value of the edge until a signal of the condition is next active (LRM 14.7.4, 16.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of k3 has no item: the guard condition has an edge by an event, a last value or an edge function, so that GUARD keeps the value of the edge until a signal of the condition is next active (LRM 14.7.4, 16.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(3) has no item: the guard condition has an edge by an event, a last value or an edge function, so that GUARD keeps the value of the edge until a signal of the condition is next active (LRM 14.7.4, 16.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0711]: the driver of t1 has no item: the driver is disconnected 2000000 fs after the guard becomes false (LRM 7.4, 11.6) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of t2 has no item: t2 is assigned with different delays (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of k4 has no item: k4 keeps its value while its driver is off, which can remove a value that is still to come after a delay (LRM 10.5.2.2, 14.7.3.2) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0716]: the driver of b2 has no item: the driver of b2 is off on one path of the process and keeps what it has on another one (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of vb has no item: a driver that is turned off in part, next to or by an index that is not static, is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(4) has no item: a process that waits for the signal GUARD before its first run is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(5) has no item: an edge is of something else than a scalar signal of type BIT, BOOLEAN or STD_ULOGIC with a static name (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(6) has no item: a call of a subprogram in a guard condition is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0716]: the driver of b3 has no item: an edge decides whether the driver of b3 is off (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0716]: the driver of b4 has no item: the driver of b4 is off on one path of the process and keeps what it has on another one (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0715]: the driver of b5 has no item: b5 depends outside an edge on a variable that an edge stores and on what is present, so that it changes at the edge and between edges (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the drivers of vk and other signals have no items: a driver that is turned off in part, next to or by an index that is not static, is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of vn has no item: a driver that is off in some elements is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of kf1 has no item: the process does not wait for en (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of kf2 has no item: the process does not wait for en (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, en, r, d, e : in std_logic; i : in integer range 0 to 3; q : out std_logic_vector(0 to 6));
end entity;
architecture rtl of top is
  signal kf1, kf2 : std_logic register;
  function f(x : std_logic) return boolean is
  begin
    return x = '1';
  end function;
  signal b1, b2, b3, b4, b5 : std_logic bus;
  signal k1, k2, k3, k4 : std_logic register;
  signal vb, vk, vn : std_logic_vector(3 downto 0) bus;
  signal t1, t2 : std_logic bus;
  disconnect t1 : std_logic after 2 ns;
begin
  edge : block (not c'stable and c = '1') is
  begin
    b1 <= guarded d;
    k1 <= guarded d;
    k1 <= guarded e;
    q(0) <= guarded d when rising_edge(c) else e;
    process (guard, d) begin
      if guard then q(1) <= d; end if;
    end process;
  end block;
  event : block (c'event and c = '1') is
  begin
    k2 <= guarded d;
    q(2) <= guarded d;
  end block;
  func : block (rising_edge(c)) is
  begin
    k3 <= guarded d;
  end block;
  last : block (not c'stable and c = '1' and c'last_value = '0') is
  begin
    q(3) <= guarded d;
  end block;
  level : block (en = '1') is
  begin
    t1 <= guarded d;
    t2 <= guarded d after 1 ns;
    k4 <= guarded d after 1 ns;
    b2 <= guarded d when r = '1';
    vb(i) <= guarded d;
    process begin
      wait until guard;
      q(4) <= d;
    end process;
    process (guard) begin
      if guard'event and guard then q(5) <= d; end if;
    end process;
  end block;
  call : block (f(en)) is
  begin
    q(6) <= guarded d;
  end block;
  process (all) begin
    if rising_edge(c) then
      if en = '1' then b3 <= d; else b3 <= null; end if;
    end if;
  end process;
  process (all) begin
    if en = '1' then b4 <= d; elsif r = '1' then b4 <= null; end if;
  end process;
  process (all)
    variable x : std_logic;
  begin
    if rising_edge(c) then x := d; end if;
    if en = '1' then b5 <= x and e; else b5 <= null; end if;
  end process;
  process (all) begin
    vk <= "0000";
    if en = '1' then vk(3) <= null; end if;
    vk(i) <= d;
  end process;
  process (all) begin
    vn <= null;
    if en = '1' then vn(i) <= d; end if;
  end process;
  hid : block (not c'stable and c = '1' and en = '1') is
    impure function f(x : std_logic) return std_logic is
    begin
      if en = '1' then return x; end if;
      return '0';
    end function;
  begin
    kf1 <= guarded f(d);
  end block;
  free : block (not c'stable and c = '1' and en = '1') is
    function f(x : std_logic) return std_logic is
    begin
      return not x;
    end function;
  begin
    kf2 <= guarded f(d);
  end block;
end architecture;
