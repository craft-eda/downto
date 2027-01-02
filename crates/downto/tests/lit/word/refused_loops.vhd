-- A loop is refused with `loop` where static values do not decide how often it is
-- executed: a while loop with a signal in its condition, a range with one, and a loop that
-- is left by a condition on a signal alone or never. One that takes too many steps is
-- refused with `limit`. An index with a signal is no reason against a loop (WS-9, WS-12, WS-15, LRM 10.10).
-- RUN: downto word --top work.top --max-steps 2000 t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (loop) at t.vhd:{{[0-9.]+}}: the condition of the loop is not static, so the number of its iterations is not known
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (loop) at t.vhd:{{[0-9.]+}}: the loop has a range that is not static
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (loop) at t.vhd:{{[0-9.]+}}: the loop has no end that static values decide about
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (loop) at t.vhd:{{[0-9.]+}}: the loop has no end that static values decide about
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (loop) at t.vhd:{{[0-9.]+}}: the loop has no end that static values decide about
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (limit) at t.vhd:{{[0-9.]+}}: the process takes more than 2000 steps to execute
-- CHECK-NEXT: without item: q(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (limit) at t.vhd:{{[0-9.]+}}: the process takes more than 2000 steps to execute
-- CHECK-NEXT: without item: q(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (loop) at t.vhd:{{[0-9.]+}}: the condition of the loop is not static, so the number of its iterations is not known
-- CHECK-NEXT: without item: q(6)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: latch t : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: true
-- CHECK-NEXT: data: hold with (0) => a(0) with (1) => a(1) with (2) => a(2) with (3) => a(3) with (i) => c
-- CHECK-NEXT: initial: (0, 0, 0, 0) (3 downto 0), default
-- CHECK-NEXT: sources of q: process 0, process 1, process 2, process 3, process 5, process 6, process 7; elements resolved
-- CHECK-NEXT: sources of t: item 0; elements resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0708]: the driver of q(0) has no item: the condition of the loop is not static, so the number of its iterations is not known (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0708]: the driver of q(1) has no item: the loop has a range that is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0708]: the driver of q(2) has no item: the loop has no end that static values decide about (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0708]: the driver of q(3) has no item: the loop has no end that static values decide about (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0708]: the process has no items: the loop has no end that static values decide about (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0709]: the driver of q(4) has no item: the process takes more than 2000 steps to execute (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0709]: the driver of q(5) has no item: the process takes more than 2000 steps to execute (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0708]: the driver of q(6) has no item: the condition of the loop is not static, so the number of its iterations is not known (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a : in std_logic_vector(3 downto 0); c : in std_logic; i : in integer range 0 to 3;
        q : out std_logic_vector(0 to 7); t : out std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
begin
  process (all) begin
    while c = '1' loop
      q(0) <= a(0);
    end loop;
  end process;
  process (all) begin
    q(1) <= '0';
    for k in 0 to i loop
      q(1) <= a(k);
    end loop;
  end process;
  process (all) begin
    loop
      q(2) <= a(0);
      exit when c = '1';
    end loop;
  end process;
  process (all) variable k : integer; begin
    k := 0;
    loop
      k := (k + 1) mod 4;
      exit when a(k) = '1';
    end loop;
    q(3) <= a(k);
  end process;
  process (all) begin
    loop
      null;
    end loop;
  end process;
  process (all) variable k : integer; begin
    k := 0;
    while k < 1000 loop
      k := k + 1;
    end loop;
    q(4) <= c;
  end process;
  process (all) begin
    for k in 1 to 1000 loop
      q(5) <= c;
    end loop;
  end process;
  -- A stored variable is not static either.
  process (all) variable k : integer := 0; begin
    while k < 3 loop
      k := k + 1;
    end loop;
    q(6) <= a(k);
  end process;
  -- It selects from all elements, which are then one part.
  process (all) begin
    for k in 0 to 3 loop
      t(k) <= a(k);
    end loop;
    t(i) <= c;
  end process;
end architecture;
