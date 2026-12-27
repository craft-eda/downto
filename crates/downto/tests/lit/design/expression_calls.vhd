-- The arguments of a call are in the order of the parameters with the defaults
-- filled in. A function of a bundled package is named by its declaration, and
-- one of the design is a callee, once for all calls in the unit that give its
-- parameters the same subtypes (DS-9, DS-10, DS-11, DS-12, LRM 9.3.4).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std_ulogic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 3: ieee.numeric_std.unresolved_unsigned array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 4: ieee.numeric_std.unresolved_unsigned array (type 1 range 7 downto 0) of type 2
-- CHECK-NEXT: type 5: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 6: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 7: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 8: unresolved_unsigned = ieee.numeric_std.unresolved_unsigned array (type 1 range <>) of type 2
-- CHECK-NEXT: type 9: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port b : in type 0, unresolved at
-- CHECK-NEXT: port u : in type 3, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: signal m1 : type 0, unresolved at
-- CHECK-NEXT: signal m2 : type 0, unresolved at
-- CHECK-NEXT: signal m3 : type 0, unresolved at
-- CHECK-NEXT: signal m4 : type 0, unresolved at
-- CHECK-NEXT: signal m5 : type 0, unresolved at
-- CHECK-NEXT: signal w : type 4, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: m1 <= subprogram 0(a, 5, true) : type 0
-- CHECK-NEXT: process in block 0: assignment on b, a at
-- CHECK-NEXT: m2 <= subprogram 0(a, b, false) : type 0
-- CHECK-NEXT: process in block 0: assignment on u at
-- CHECK-NEXT: m3 <= ieee.numeric_std.to_integer[ieee.numeric_std.unresolved_unsigned return std.standard.integer](u) : type 1
-- CHECK-NEXT: process in block 0: assignment on u at
-- CHECK-NEXT: w <= ieee.numeric_std.resize[ieee.numeric_std.unresolved_unsigned, std.standard.integer return ieee.numeric_std.unresolved_unsigned](u, 8) as type 4
-- CHECK-NEXT: process in block 0: assignment on a, b at
-- CHECK-NEXT: m4 <= minimum(a, b) : type 5
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: m5 <= subprogram 0(3, a, true) : type 0
-- CHECK-NEXT: subprogram 0: function work.top(rtl).pick[std.standard.integer, std.standard.integer, std.standard.boolean return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter y : constant in type 0 at
-- CHECK-NEXT: parameter z : constant in type 9 at
-- CHECK-NEXT: return value x
-- FILE: t.vhd
library ieee;
use ieee.numeric_std.all;
entity top is
  port (a, b : in integer; u : in unsigned(3 downto 0));
end entity;
architecture rtl of top is
  function pick(x : integer; y : integer := 5; z : boolean := true) return integer is
  begin
    return x;
  end function;
  signal m1, m2, m3, m4, m5 : integer;
  signal w : unsigned(7 downto 0);
begin
  m1 <= pick(a);
  m2 <= pick(z => false, y => b, x => a);
  m3 <= to_integer(u);
  w <= resize(u, 8);
  m4 <= minimum(a, b);
  m5 <= pick(1 + 2, a);
end architecture;
