-- An item has the delay of the assignments of its driver, which are all of one
-- delay and mechanism. A driver that one run assigns twice has an item if its
-- pulse rejection limit is zero or its delay is transport: with any other limit
-- the first assignment can remove a value to come that the last one alone would
-- keep (WS-5, WS-12, LRM 10.5.2.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q : type 0, start run, reject 2000000 fs inertial after 2000000 fs, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): b, else '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign r : type 0, start run, transport after 2000000 fs, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): b, else '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign s : type 0, start run, reject 0 fs inertial after 2000000 fs, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): b, else '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: t is assigned twice in one run with a pulse rejection limit, where the first assignment can remove a value that is still to come and that the last one alone would keep (LRM 10.5.2.2)
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: u is assigned with different delays
-- CHECK-NEXT: without item: u
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: v is assigned with different delays
-- CHECK-NEXT: without item: v
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: the waveform has 2 elements
-- CHECK-NEXT: without item: w
-- CHECK-NEXT: sources of q: item 0; resolved
-- CHECK-NEXT: sources of r: item 1; resolved
-- CHECK-NEXT: sources of s: item 2; resolved
-- CHECK-NEXT: sources of t: process 3; resolved
-- CHECK-NEXT: sources of u: process 4; resolved
-- CHECK-NEXT: sources of v: process 5; resolved
-- CHECK-NEXT: sources of w: process 6; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of t has no item: t is assigned twice in one run with a pulse rejection limit, where the first assignment can remove a value that is still to come and that the last one alone would keep (LRM 10.5.2.2) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of u has no item: u is assigned with different delays (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of v has no item: v is assigned with different delays (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of w has no item: the waveform has 2 elements (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b : in std_logic; q, r, s, t, u, v, w : out std_logic);
end entity;
architecture rtl of top is
begin
  process (all) begin
    if a = '1' then
      q <= b after 2 ns;
    else
      q <= '0' after 2 ns;
    end if;
  end process;
  process (all) begin
    r <= transport '0' after 2 ns;
    if a = '1' then
      r <= transport b after 2 ns;
    end if;
  end process;
  process (all) begin
    s <= reject 0 ns inertial '0' after 2 ns;
    if a = '1' then
      s <= reject 0 ns inertial b after 2 ns;
    end if;
  end process;
  process (all) begin
    t <= '0' after 2 ns;
    if a = '1' then
      t <= b after 2 ns;
    end if;
  end process;
  process (all) begin
    if a = '1' then
      u <= b after 2 ns;
    else
      u <= '0' after 1 ns;
    end if;
  end process;
  process (all) begin
    v <= '0';
    if a = '1' then
      v <= b after 1 ns;
    end if;
  end process;
  process (all) begin
    w <= a, b after 1 ns;
  end process;
end architecture;
