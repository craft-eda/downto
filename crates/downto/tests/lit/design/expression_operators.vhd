-- An operator is the operation overload resolution chose: a predefined one of
-- the type of its operands, one of an IEEE package by its declaration, or a
-- function of the design, whatever its name (DS-9, DS-11, LRM 4.5.2, 9.2,
-- 16.8). The result of a logical operator has the index range of its left
-- operand, that of a concatenation starts at the left bound of the index
-- subtype (LRM 9.2.2, 9.2.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 1 range 3 downto 0) of type 0
-- CHECK-NEXT: type 3: std.standard.integer range 0 to 7
-- CHECK-NEXT: type 4: std_ulogic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 5: ieee.numeric_std.unresolved_unsigned array (type 1 range 3 downto 0) of type 4
-- CHECK-NEXT: type 6: level = work.top(rtl).level enumeration (low, high) range low to high
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 1 range 0 to 5) of type 0
-- CHECK-NEXT: type 8: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 9: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 10: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 11: std.standard.bit_vector array (type 1 range 0 to 4) of type 0
-- CHECK-NEXT: type 12: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 13: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 14: std.standard.bit_vector array (type 1 range 0 to 3) of type 0
-- CHECK-NEXT: type 15: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 16: unresolved_unsigned = ieee.numeric_std.unresolved_unsigned array (type 1 range <>) of type 4
-- CHECK-NEXT: type 17: work.top(rtl).level enumeration (low, high) range low to high
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port b : in type 0, unresolved at
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: port n : in type 3, unresolved at
-- CHECK-NEXT: port u : in type 5, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: signal l : type 6, unresolved at
-- CHECK-NEXT: signal q1 : type 0, unresolved at
-- CHECK-NEXT: signal q2 : type 0, unresolved at
-- CHECK-NEXT: signal w : type 2, unresolved at
-- CHECK-NEXT: signal x : type 7, unresolved at
-- CHECK-NEXT: signal t : type 8, unresolved at
-- CHECK-NEXT: signal m : type 9, unresolved at
-- CHECK-NEXT: signal s : type 5, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: process in block 0: assignment on a, b at
-- CHECK-NEXT: q1 <= ((not a) xor b) : type 10
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: w <= (v and (not v)) : type 2
-- CHECK-NEXT: process in block 0: assignment on v, a at
-- CHECK-NEXT: x <= ((v & a) & '1') : type 7
-- CHECK-NEXT: process in block 0: assignment on n, v at
-- CHECK-NEXT: t <= ((n < 3) or (v = "0101" (0 to 3))) : type 13
-- CHECK-NEXT: process in block 0: assignment on n at
-- CHECK-NEXT: m <= ((- (n * 2)) + ((abs n) mod 9)) : type 12
-- CHECK-NEXT: process in block 0: assignment on u at
-- CHECK-NEXT: s <= ieee.numeric_std."+"[ieee.numeric_std.unresolved_unsigned, std.standard.integer return ieee.numeric_std.unresolved_unsigned](u, 1) as type 5
-- CHECK-NEXT: process in block 0: assignment on l at
-- CHECK-NEXT: l <= subprogram 0(l, high) : type 6
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: q2 <= (and v) : type 10
-- CHECK-NEXT: subprogram 0: function work.top(rtl)."or"[work.top(rtl).level, work.top(rtl).level return work.top(rtl).level] return type 6 in block 0 at
-- CHECK-NEXT: parameter l : constant in type 6 at
-- CHECK-NEXT: parameter r : constant in type 6 at
-- CHECK-NEXT: return value l
-- FILE: t.vhd
library ieee;
use ieee.numeric_std.all;
entity top is
  port (a, b : in bit; v : in bit_vector(3 downto 0); n : in integer range 0 to 7;
        u : in unsigned(3 downto 0));
end entity;
architecture rtl of top is
  type level is (low, high);
  function "or" (l, r : level) return level is
  begin
    return l;
  end function;
  signal l : level;
  signal q1, q2 : bit;
  signal w : bit_vector(3 downto 0);
  signal x : bit_vector(0 to 5);
  signal t : boolean;
  signal m : integer;
  signal s : unsigned(3 downto 0);
begin
  q1 <= not a xor b;
  w <= v and not v;
  x <= v & a & '1';
  t <= n < 3 or v = "0101";
  m <= -n * 2 + abs n mod 3 ** 2;
  s <= u + 1;
  l <= l or high;
  q2 <= and v;
end architecture;
