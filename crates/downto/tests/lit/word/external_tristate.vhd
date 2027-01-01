-- A three-state bus whose drivers are in the unit of the signal and behind
-- external names elsewhere. Each has an item, and the unit of the signal has
-- all of them as sources (WS-8, WS-10, WS-11, LRM 8.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.driver(rtl)
-- CHECK: port en : in type 1, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port d : in type 1, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:bus_line : type 1, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: tristate :top:bus_line : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: sources of :top:bus_line: item 0; resolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port en : in type 2, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port d : in type 2, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 3, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal bus_line : type 3, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance a in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => en(0)
-- CHECK-NEXT: port 1 => d(0)
-- CHECK-NEXT: instance b in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => en(1)
-- CHECK-NEXT: port 1 => d(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: tristate bus_line : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en(2) = '1')
-- CHECK-NEXT: data: d(2)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign q : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: bus_line
-- CHECK-NEXT: sources of q: item 1; resolved
-- CHECK-NEXT: sources of bus_line: item 0, external in :top by :top:a, external in :top by :top:b; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity driver is
  generic (n : natural);
  port (en, d : in std_logic);
end entity;
architecture rtl of driver is
begin
  << signal .top.bus_line : std_logic >> <= d when en = '1' else 'Z';
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (en, d : in std_logic_vector(0 to 2); q : out std_logic);
end entity;
architecture rtl of top is
  signal bus_line : std_logic;
begin
  a : entity work.driver generic map (1) port map (en(0), d(0));
  b : entity work.driver generic map (1) port map (en(1), d(1));
  bus_line <= d(2) when en(2) = '1' else 'Z';
  q <= bus_line;
end architecture;
