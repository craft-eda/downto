library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package scaling_pkg is
  function scale(x : signed; shift : natural := 4) return signed;
  function saturate(x : signed; bits : positive) return signed;
end package scaling_pkg;

package body scaling_pkg is
  function scale(x : signed; shift : natural := 2) return signed is
  begin
    return shift_right(x, shift);
  end function;

  function saturate(x : signed; bits : positive) return signed is
    constant HI : signed(x'length - 1 downto 0) := to_signed(2 ** (bits - 1) - 1, x'length);
    constant LO : signed(x'length - 1 downto 0) := to_signed(-(2 ** (bits - 1)), x'length);
  begin
    if x > HI then
      return HI;
    elsif x < LO then
      return LO;
    end if;
    return x;
  end function;
end package body scaling_pkg;
