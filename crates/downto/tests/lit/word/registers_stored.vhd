-- An edge can store variables, of which a register reads what they had before the
-- edge. A driver has a register for the parts that an edge gives a value and a
-- latch for the others. An event on `en` alone is a level that lets `d` through,
-- for which the process has to wait (WS-5, WS-7, WS-8, LRM 6.4.2.4, 10.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: state 0: variable v of process 3 : type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: expr 2 : type 7 = (r = '1')
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1
-- CHECK-NEXT: item 0: register n(3 downto 1) : type 9, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async expr 2: "000" (3 downto 1)
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': n(2 downto 0) as type 9
-- CHECK-NEXT: initial: (0, 0, 0) (3 downto 1), default
-- CHECK-NEXT: item 1: latch n(0 downto 0) : type 11, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 2
-- CHECK-NEXT: data: "0" (0 downto 0)
-- CHECK-NEXT: initial: (0) (0 downto 0), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for i
-- CHECK-NEXT: without item: m
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for d
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2, 3
-- CHECK-NEXT: item 2: register state 0 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 3: register q(1) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': state 0
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: register s : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (r = '1'): s, else d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: register q(2) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': case d, '1': '0', others: hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 3, item 5, process 2; elements resolved
-- CHECK-NEXT: sources of n: item 0, item 1; elements resolved
-- CHECK-NEXT: sources of m: process 1; elements resolved
-- CHECK-NEXT: sources of s: item 4; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of m has no item: the process does not wait for i (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of q(0) has no item: the process does not wait for d (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, en, d : in std_logic; i : in integer range 0 to 3; q : out std_logic_vector(0 to 3));
end entity;
architecture rtl of top is
  signal n, m, k : std_logic_vector(3 downto 0);
  signal s : std_logic;
begin
  -- Element 0 is set by a level and by no edge.
  process (c, r) begin
    if r = '1' then n <= "0000"; elsif rising_edge(c) then n(3 downto 1) <= n(2 downto 0); end if;
  end process;
  process (c, r) begin if r = '1' then m(i) <= '0'; elsif rising_edge(c) then m <= n; end if; end process;
  -- An event on `en` alone is no edge, but causes a run.
  process begin wait until c = '1' and en = '1'; q(0) <= d; end process;
  process (c)
    variable v : std_logic;
  begin
    if rising_edge(c) then q(1) <= v; v := d; end if;
  end process;
  -- The value of the own signal in an asynchronous branch.
  process (all) begin if r = '1' then s <= s; elsif rising_edge(c) then s <= d; end if; end process;
  process (c) begin if rising_edge(c) then case d is when '1' => q(2) <= '0'; when others => null; end case; end if; end process;
end architecture;
