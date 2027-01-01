-- An assignment that keeps what its target has stores the value of its own
-- driver only where that is the value of the signal. A signal by an external
-- name has other drivers in its unit, or can have them, so the item reads the
-- signal. A process without an assignment for some input is a latch all the
-- same (WS-6, WS-8, WS-10, LRM 8.7, 14.7.3.3). A source by an external name
-- counts in the unit of the signal too: k would be a latch without it.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: port d : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port en : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal k : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal l : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign k : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): d, else k
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: latch l : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of k: item 0, external in :top:u by :top; resolved
-- CHECK-NEXT: sources of l: item 1; resolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port d : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port en : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:k : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: port 1 => en
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign :top:u:k : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](d), else global 0
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: latch :top:u:k : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: '1'
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of :top:u:k: item 0, item 1; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity leaf is
  port (d, en : in std_logic);
end entity;
architecture rtl of leaf is
  signal k, l : std_logic;
begin
  k <= d when en = '1' else k;
  l <= d when en = '1' else l;
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (d, en : in std_logic);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf port map (d, en);
  << signal .top.u.k : std_logic >>
    <= not d when en = '1' else << signal .top.u.k : std_logic >>;
  process (all) begin
    if en = '1' then
      << signal .top.u.k : std_logic >> <= '1';
    end if;
  end process;
end architecture;
