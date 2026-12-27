-- A function of a package instance the design makes of a bundled package is
-- a subprogram of the design. One of an instance the library itself holds is
-- an operation of that library (DS-10, DS-11, LRM 4.9, 16.10).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std_ulogic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 2: ieee.fixed_pkg.unresolved_ufixed array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: work.own_fixed.unresolved_ufixed array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 4: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 5: ieee.std_logic_1164.std_ulogic_vector array (type 4 range 3 downto 0) of type 1
-- CHECK-NEXT: type 6: std_logic_vector = ieee.std_logic_1164.std_ulogic_vector array (type 4 range <>) of type 1
-- CHECK-NEXT: type 7: std_ulogic_vector = ieee.std_logic_1164.std_ulogic_vector array (type 4 range <>) of type 1
-- CHECK-NEXT: type 8: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 9: ieee.std_logic_1164.std_ulogic_vector array (type 4 range 0 downto 1) of type 1
-- CHECK-NEXT: port a : in type 2, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: port b : in type 3, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: signal x : type 5, unresolved at
-- CHECK-NEXT: signal y : type 5, unresolved at
-- CHECK-NEXT: global 0 work.own_fixed(body).nslv : type 9 = "" (0 downto 1) at
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: x <= ieee.fixed_pkg.to_slv[ieee.fixed_generic_pkg.unresolved_ufixed return ieee.std_logic_1164.std_ulogic_vector](a) as type 5
-- CHECK-NEXT: process in block 0: assignment on b at
-- CHECK-NEXT: y <= subprogram 1(b) as type 5
-- CHECK-NEXT: subprogram 0: function work.own_fixed.to_sulv[ieee.fixed_generic_pkg.unresolved_ufixed return ieee.std_logic_1164.std_ulogic_vector] return type 7 at
-- CHECK-NEXT: parameter arg : constant in type 3 at
-- CHECK-NEXT: variable intermediate_result : type 3 at
-- CHECK-NEXT: if false
-- CHECK-NEXT: return value global 0
-- CHECK-NEXT: intermediate_result := arg
-- CHECK-NEXT: return value intermediate_result as type 5
-- CHECK-NEXT: subprogram 1: function work.own_fixed.to_slv[ieee.fixed_generic_pkg.unresolved_ufixed return ieee.std_logic_1164.std_ulogic_vector] return type 6 at
-- CHECK-NEXT: parameter arg : constant in type 3 at
-- CHECK-NEXT: return value subprogram 0(arg) : type 7
-- FILE: t.vhd
library ieee;
package own_fixed is new ieee.fixed_generic_pkg
  generic map (fixed_guard_bits => 0);
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a : in ieee.fixed_pkg.ufixed(3 downto 0); b : in work.own_fixed.ufixed(3 downto 0));
end entity;
architecture rtl of top is
  signal x, y : std_ulogic_vector(3 downto 0);
begin
  x <= ieee.fixed_pkg.to_slv(a);
  y <= work.own_fixed.to_slv(b);
end architecture;
