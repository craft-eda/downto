-- A variable is checked like a driver where an item reads its state, also at an edge
-- alone: a second run has to leave it, its process waits for all that it is computed
-- from, and no edge gives it another value than a level does. A condition that only
-- a second run evaluates may be no error. The value at the start of what is computed
-- from a variable is that of the operation (WS-5, WS-7, WS-8, LRM 6.4.2.4, 8.4, 9.2.2,
-- 16.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: v can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for en, d
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (state_mix) at t.vhd:{{[0-9.]+}}: v depends outside an edge on a variable that an edge stores and on what is present, so that it changes at the edge and between edges
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(3) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: latch q(4) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](d)
-- CHECK-NEXT: initial: 3, given
-- CHECK-NEXT: sources of q: item 0, process 0, process 1, process 2, process 3; elements resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0714]: the driver of q(0) has no item: v can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of q(1) has no item: the process does not wait for en, d (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0715]: the driver of q(2) has no item: v depends outside an edge on a variable that an edge stores and on what is present, so that it changes at the edge and between edges (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0714]: the driver of q(3) has no item: q(3) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4) (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, en, d, e : in std_logic; n : in integer range 0 to 7; a : in std_logic_vector(3 downto 0);
        q : out std_logic_vector(0 to 4));
end entity;
architecture rtl of top is
begin
  process (c, en, d) variable v : std_logic := '0'; begin
    if en = '1' then v := v xor d; end if;
    if rising_edge(c) then q(0) <= v; end if;
  end process;
  process (c) variable v : std_logic; begin
    if en = '1' then v := d; end if;
    if rising_edge(c) then q(1) <= v; end if;
  end process;
  process (all) variable v : std_logic; begin
    if rising_edge(c) then q(2) <= v; end if;
    if en = '1' then v := d; end if;
    if rising_edge(c) then v := e; end if;
  end process;
  process (all) variable v : std_logic; begin
    if v = '1' then
      if a(n) = '1' then q(3) <= d; else q(3) <= d; end if;
    else
      q(3) <= d;
    end if;
    if en = '1' then v := '1'; end if;
  end process;
  process (all) variable v : std_logic := 'L'; begin
    if en = '1' then v := d; end if;
    q(4) <= not v;
  end process;
end architecture;
