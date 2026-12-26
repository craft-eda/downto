-- An actual that is an expression is given as one (DS-7, DS-9, LRM 6.5.6.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 3: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: port d : in type 2, unresolved at
-- CHECK-NEXT: port e : in type 3, unresolved at
-- CHECK: unit 1: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 3: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 4: std_ulogic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 5: ieee.numeric_std.unresolved_unsigned array (type 0 range 0 downto 0) of type 4
-- CHECK-NEXT: type 6: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 7: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 8: std.standard.bit_vector array (type 0 range 0 to 1) of type 1
-- CHECK-NEXT: type 9: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: port n : in type 3, unresolved at
-- CHECK-NEXT: port s : in type 5, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: instance u in block 0: unit 0 at
-- CHECK-NEXT: port 0 => (not v) : type 2
-- CHECK-NEXT: port 1 => (n > 3) : type 7
-- CHECK-NEXT: instance w in block 0: unit 0 at
-- CHECK-NEXT: port 0 => (v(0) & v(1)) : type 8
-- CHECK-NEXT: port 1 => false
-- CHECK-NEXT: instance x in block 0: unit 0 at
-- CHECK-NEXT: port 0 => (others => v(ieee.numeric_std.to_integer[ieee.numeric_std.unresolved_unsigned return std.standard.integer](s))) : type 2
-- CHECK-NEXT: port 1 => ((n > 3) and (v(n) = '1')) : type 7
-- FILE: t.vhd
entity leaf is
  port (d : in bit_vector(1 downto 0); e : in boolean);
end entity;
architecture rtl of leaf is
begin
end architecture;
library ieee;
use ieee.numeric_std.all;
entity top is
  port (v : in bit_vector(1 downto 0); n : in integer; s : in unsigned(0 downto 0));
end entity;
architecture rtl of top is
begin
  u : entity work.leaf port map (d => not v, e => n > 3);
  w : entity work.leaf port map (d => v(0) & v(1), e => 2 > 3);
  x : entity work.leaf port map (d => (others => v(to_integer(s))), e => n > 3 and v(n) = '1');
end architecture;
