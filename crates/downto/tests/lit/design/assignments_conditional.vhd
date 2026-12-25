-- A conditional assignment is an if statement and a selected one a case
-- statement, matching where it is written so. Its branches share the target
-- and the pulse rejection limit. The word `unaffected` is a waveform without elements
-- (DS-8, DS-9, LRM 9.2.9, 10.5.3, 10.5.4, 11.6).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: std_ulogic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: ieee.std_logic_1164.std_ulogic_vector array (type 1 range 1 downto 0) of type 0
-- CHECK-NEXT: type 3: std.standard.integer range 0 to 7
-- CHECK-NEXT: type 4: ieee.std_logic_1164.std_ulogic_vector array (type 1 range 0 to 2) of type 0
-- CHECK-NEXT: type 5: ieee.std_logic_1164.std_ulogic_vector array (type 1 range 3 downto 0) of type 0
-- CHECK-NEXT: type 6: ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 7: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 8: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 9: std.standard.time physical (fs = 1, ps = 1000, ns = 1000000, us = 1000000000, ms = 1000000000000, sec = 1000000000000000, min = 60000000000000000, hr = 3600000000000000000) range -9223372036854775808 fs to 9223372036854775807 fs
-- CHECK-NEXT: type 10: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port b : in type 0, unresolved at
-- CHECK-NEXT: port c : in type 0, unresolved at
-- CHECK-NEXT: port sel : in type 2, unresolved at
-- CHECK-NEXT: port n : in type 3, unresolved at
-- CHECK-NEXT: signal q : type 4, unresolved at
-- CHECK-NEXT: signal w : type 5, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: process in block 0: assignment on a, b, c at
-- CHECK-NEXT: if (b = '1') : type 7
-- CHECK-NEXT: q(0) <= a
-- CHECK-NEXT: elsif ieee.std_logic_1164."??"[ieee.std_logic_1164.std_ulogic return std.standard.boolean](c) : type 8
-- CHECK-NEXT: q(0) <= b
-- CHECK-NEXT: else
-- CHECK-NEXT: q(0) <= '0'
-- CHECK-NEXT: process in block 0: assignment on a, n at
-- CHECK-NEXT: if (n = 1) : type 7
-- CHECK-NEXT: q(1) <= reject 1000000 fs inertial a after 2000000 fs
-- CHECK-NEXT: elsif (n = 2) : type 7
-- CHECK-NEXT: q(1) <= reject 1000000 fs inertial unaffected
-- CHECK-NEXT: process in block 0: assignment on sel, a, b at
-- CHECK-NEXT: case sel
-- CHECK-NEXT: when "00" (0 to 1)
-- CHECK-NEXT: q(2) <= a
-- CHECK-NEXT: when "01" (0 to 1) | "10" (0 to 1)
-- CHECK-NEXT: q(2) <= b
-- CHECK-NEXT: when others
-- CHECK-NEXT: q(2) <= unaffected
-- CHECK-NEXT: process in block 0: assignment on sel, n, a, b at
-- CHECK-NEXT: case? sel
-- CHECK-NEXT: when "1-" (0 to 1)
-- CHECK-NEXT: w(n) <= a
-- CHECK-NEXT: when others
-- CHECK-NEXT: w(n) <= b
-- CHECK-NEXT: process in block 0: assignment on n, a, b, q(0) at
-- CHECK-NEXT: case n
-- CHECK-NEXT: when 0 to 3
-- CHECK-NEXT: w <= (others => a) : type 5
-- CHECK-NEXT: when 4 | 6
-- CHECK-NEXT: w <= "0000" (3 downto 0)
-- CHECK-NEXT: when others
-- CHECK-NEXT: w <= (b, others => q(0)) : type 5
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_ulogic; sel : in std_ulogic_vector(1 downto 0); n : in integer range 0 to 7);
end entity;
architecture rtl of top is
  signal q : std_ulogic_vector(0 to 2);
  signal w : std_logic_vector(3 downto 0);
begin
  q(0) <= a when b = '1' else b when c else '0';
  q(1) <= reject 1 ns inertial a after 2 ns when n = 1 else unaffected when n = 2;
  with sel select q(2) <=
    a when "00",
    b when "01" | "10",
    unaffected when others;
  with sel select? w(n) <=
    a when "1-",
    b when others;
  with n select w <=
    (others => a) when 0 to 3,
    "0000" when 4 | 6,
    (b, others => q(0)) when others;
end architecture;
