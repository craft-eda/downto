-- A register or latch that drives an external name starts with the default
-- value that the declaration of the object gives, as every driver of it does
-- (WS-3, WS-7, WS-11, LRM 8.7, 14.7.3.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: signal v : type 2, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] = "01ZH" (0 to 3) at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal l : type 3, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] = 'L' at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal n : type 3, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: sources of v: external in :top:u by :top; elements resolved
-- CHECK-NEXT: sources of l: external in :top:u by :top; resolved
-- CHECK-NEXT: sources of n: external in :top:u by :top; resolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port clk : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port en : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port d : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:v : type 4, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:u:n : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 2 :top:u:l : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1
-- CHECK-NEXT: item 0: register :top:u:v(3) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 7, given
-- CHECK-NEXT: item 1: register :top:u:n : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: latch :top:u:l : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 6, given
-- CHECK-NEXT: sources of :top:u:v: item 0; elements resolved
-- CHECK-NEXT: sources of :top:u:n: item 1; resolved
-- CHECK-NEXT: sources of :top:u:l: item 2; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity leaf is
end entity;
architecture rtl of leaf is
  signal v : std_logic_vector(0 to 3) := "01ZH";
  signal l : std_logic := 'L';
  signal n : std_logic;
begin
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (clk, en, d : in std_logic);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  process (clk)
    alias back is << signal .top.u.v : std_logic_vector(3 downto 0) >>;
  begin
    if rising_edge(clk) then
      back(0) <= d;
      << signal .top.u.n : std_logic >> <= d;
    end if;
  end process;
  process (en, d) begin
    if en = '1' then
      << signal .top.u.l : std_logic >> <= d;
    end if;
  end process;
end architecture;
