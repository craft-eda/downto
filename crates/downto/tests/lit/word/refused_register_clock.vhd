-- An edge that is used in another way than as a condition of a register, that
-- overrides an asynchronous value, or that gives another value than any order of
-- clock branches when it coincides with another one is refused with `clock` (WS-7,
-- WS-12, RTL 6.1.1, 6.1.3.1, 6.1.3.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge gives q(0) another value than the asynchronous branch does whose condition holds
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge gives q(1) another value than the asynchronous branch does whose condition holds
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: q(2) gets a value from edges that occur in one cycle that no order of clock branches gives
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: q(3) gets a value from edges that occur in one cycle that no order of clock branches gives
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: q(4) gets a value from edges that occur in one cycle that no order of clock branches gives
-- CHECK-NEXT: without item: q(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: q(5) gets a value from edges that occur in one cycle that no order of clock branches gives
-- CHECK-NEXT: without item: q(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: q(6) is assigned without an edge on every path, and another value with one
-- CHECK-NEXT: without item: q(6)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: q(7) is assigned without an edge on every path, and another value with one
-- CHECK-NEXT: without item: q(7)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: q(8) is assigned without an edge on every path, and another value with one
-- CHECK-NEXT: without item: q(8)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an event is used without the level that the signal has after it, which gives an edge its direction
-- CHECK-NEXT: without item: q(9)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an event is used without the level that the signal has after it, which gives an edge its direction
-- CHECK-NEXT: without item: q(10)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: the level after an event is not that of '0' or '1', so the edge has no direction (LRM 16.8.2.4.2)
-- CHECK-NEXT: without item: q(11)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an event is used without the level that the signal has after it, which gives an edge its direction
-- CHECK-NEXT: without item: q(12)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge of a signal is used in another way than as a condition of a register
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge of a signal is used in another way than as a condition of a register
-- CHECK-NEXT: without item: q(13)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge of a signal is used in another way than as a condition of a register
-- CHECK-NEXT: without item: q(14)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge is of something else than a scalar signal of type BIT, BOOLEAN or STD_ULOGIC with a static name
-- CHECK-NEXT: without item: q(15)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge is of something else than a scalar signal of type BIT, BOOLEAN or STD_ULOGIC with a static name
-- CHECK-NEXT: without item: q(16)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge gives q(17) another value than the asynchronous branch does whose condition holds
-- CHECK-NEXT: without item: q(17)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: q(18) is assigned without an edge on every path, and another value with one
-- CHECK-NEXT: without item: q(18)
-- CHECK-NEXT: sources of q: process 0, process 1, process 2, process 3, process 4, process 5, process 6, process 7, process 8, process 9, process 10, process 11, process 12, process 14, process 15, process 16, process 17, process 18, process 19; elements resolved
-- CHECK-NEXT: sources of t: process 13; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(0) has no item: an edge gives q(0) another value than the asynchronous branch does whose condition holds (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(1) has no item: an edge gives q(1) another value than the asynchronous branch does whose condition holds (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(2) has no item: q(2) gets a value from edges that occur in one cycle that no order of clock branches gives (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(3) has no item: q(3) gets a value from edges that occur in one cycle that no order of clock branches gives (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(4) has no item: q(4) gets a value from edges that occur in one cycle that no order of clock branches gives (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(5) has no item: q(5) gets a value from edges that occur in one cycle that no order of clock branches gives (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(6) has no item: q(6) is assigned without an edge on every path, and another value with one (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(7) has no item: q(7) is assigned without an edge on every path, and another value with one (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(8) has no item: q(8) is assigned without an edge on every path, and another value with one (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(9) has no item: an event is used without the level that the signal has after it, which gives an edge its direction (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(10) has no item: an event is used without the level that the signal has after it, which gives an edge its direction (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(11) has no item: the level after an event is not that of '0' or '1', so the edge has no direction (LRM 16.8.2.4.2) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(12) has no item: an event is used without the level that the signal has after it, which gives an edge its direction (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of t has no item: an edge of a signal is used in another way than as a condition of a register (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(13) has no item: an edge of a signal is used in another way than as a condition of a register (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(14) has no item: an edge of a signal is used in another way than as a condition of a register (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(15) has no item: an edge is of something else than a scalar signal of type BIT, BOOLEAN or STD_ULOGIC with a static name (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(16) has no item: an edge is of something else than a scalar signal of type BIT, BOOLEAN or STD_ULOGIC with a static name (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(17) has no item: an edge gives q(17) another value than the asynchronous branch does whose condition holds (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(18) has no item: q(18) is assigned without an edge on every path, and another value with one (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, r, en, d : in std_logic; i : in integer range 0 to 1; v : in std_logic_vector(0 to 1);
        q : out std_logic_vector(0 to 18));
end entity;
architecture rtl of top is
  type level is (low, high);
  signal l : level;
  signal t : boolean;
begin
  -- The edge overrides the reset, on every path or on some.
  process (a, r) begin
    if r = '1' then q(0) <= '0'; end if;
    if rising_edge(a) then q(0) <= d; end if;
  end process;
  process (a, r) begin
    if r = '1' then q(1) <= '0'; end if;
    if rising_edge(a) then if en = '1' then q(1) <= d; end if; end if;
  end process;
  -- Neither order is right where both edges occur and the second is not enabled.
  process (a, b) begin
    if rising_edge(a) then q(2) <= d; end if;
    if rising_edge(b) then if en = '1' then q(2) <= '0'; end if; end if;
  end process;
  process (a, b) begin
    if rising_edge(a) then q(3) <= d; elsif rising_edge(b) then q(3) <= '0'; end if;
    if rising_edge(a) and rising_edge(b) then q(3) <= 'X'; end if;
  end process;
  process (a, b) begin if rising_edge(a) and rising_edge(b) then q(4) <= d; end if; end process;
  -- The two edges of one clock have a cycle in common: from '0' to '1'.
  process (a) begin
    if a'event and a = '1' then q(5) <= d; end if;
    if rising_edge(a) then if en = '1' then q(5) <= '0'; end if; end if;
  end process;
  -- An assignment without the edge on every other path.
  process (a) begin if rising_edge(a) then q(6) <= d; else q(6) <= '0'; end if; end process;
  process (a) begin if not rising_edge(a) then q(7) <= '0'; end if; end process;
  q(8) <= d when rising_edge(a) else b;
  -- An event without a level, and one with a level that is none.
  process (a) begin if a'event then q(9) <= d; end if; end process;
  process (a, b) begin if a'event and b = '1' then q(10) <= d; end if; end process;
  process (a) begin if a'event and a = 'X' then q(11) <= d; end if; end process;
  process (a) begin if a'event and a /= '0' then q(12) <= d; end if; end process;
  -- An edge in a value.
  process (all) begin t <= rising_edge(a); end process;
  process (all) begin if rising_edge(a) = true then q(13) <= d; end if; end process;
  process (all)
    variable n : boolean;
  begin
    n := rising_edge(a);
    if n then q(14) <= d; end if;
  end process;
  -- A clock of another type, or with a name that is not static.
  process (l) begin if l'event and l = high then q(15) <= d; end if; end process;
  process (v, i) begin if rising_edge(v(i)) then q(16) <= d; end if; end process;
  -- A second edge branch that takes no notice of the reset.
  process (a, r) begin
    if r = '1' then q(17) <= '0'; elsif rising_edge(a) then q(17) <= d; end if;
    if rising_edge(a) then q(17) <= '1'; end if;
  end process;
  process (a) begin if falling_edge(a) then q(18) <= d; elsif not (a'event and a = '1') then q(18) <= '0'; end if; end process;
end architecture;
