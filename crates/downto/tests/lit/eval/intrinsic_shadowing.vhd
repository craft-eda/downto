-- An intrinsic belongs to a declaration of a bundled IEEE package, not to
-- a name: a function a user declares runs its own body. In the
-- architecture, a function TO_UNSIGNED and an operator "+" declared there
-- keep the homographs of IEEE.NUMERIC_STD that the use clause makes
-- potentially visible from being directly visible (LRM 12.4 a), so `own`
-- and `hidden_add` call them; a function RESIZE with a third parameter
-- overloads RESIZE without hiding it (`overload`, `ieee_resize`); a
-- package NUMERIC_STD of library WORK has a function with the profile of
-- IEEE's TO_UNSIGNED and its own body (`work_one`). Selected names reach
-- the IEEE functions. With --no-intrinsics the bodies give the same
-- output.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).own = "0111" (3 downto 0)
-- CHECK-NEXT:   constant work.e(a).ieee_one = "0101" (3 downto 0)
-- CHECK-NEXT:   constant work.e(a).work_one = "0110" (3 downto 0)
-- CHECK-NEXT:   constant work.e(a).hidden_add = "0000" (3 downto 0)
-- CHECK-NEXT:   constant work.e(a).ieee_add = "1010" (3 downto 0)
-- CHECK-NEXT:   constant work.e(a).overload = "110101" (5 downto 0)
-- CHECK-NEXT:   constant work.e(a).ieee_resize = "000101" (5 downto 0)
-- CHECK-NEXT: work.numeric_std package t.vhd
-- CHECK-NEXT: work.numeric_std package body t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
package numeric_std is
  function to_unsigned(arg, size : natural) return unsigned;
end package;
package body numeric_std is
  function to_unsigned(arg, size : natural) return unsigned is
  begin
    return ieee.numeric_std.to_unsigned(arg + 1, size);
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity e is
end entity;
architecture a of e is
  function to_unsigned(arg, size : natural) return unsigned is
  begin
    return ieee.numeric_std.to_unsigned(arg + 2, size);
  end function;
  function "+"(l, r : unsigned) return unsigned is
  begin
    return ieee.numeric_std."-"(l, r);
  end function;
  function resize(arg : unsigned; size : natural; fill : std_ulogic) return unsigned is
    variable r : unsigned(size - 1 downto 0) := (others => fill);
  begin
    r(arg'length - 1 downto 0) := arg;
    return r;
  end function;
  constant own : unsigned := to_unsigned(5, 4);
  constant ieee_one : unsigned := ieee.numeric_std.to_unsigned(5, 4);
  constant work_one : unsigned := work.numeric_std.to_unsigned(5, 4);
  constant hidden_add : unsigned := ieee_one + ieee_one;
  constant ieee_add : unsigned := ieee.numeric_std."+"(ieee_one, ieee_one);
  constant overload : unsigned := resize(ieee_one, 6, '1');
  constant ieee_resize : unsigned := resize(ieee_one, 6);
begin
end architecture;
