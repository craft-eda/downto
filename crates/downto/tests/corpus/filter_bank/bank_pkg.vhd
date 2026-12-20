library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package bank_pkg is
  type bank_style_t is (fast, small);
  type sample_array is array (natural range <>) of signed;

  function shift_for(band : natural) return natural;
  function clamp_to(x : signed; bits : positive) return signed;
end package bank_pkg;

package body bank_pkg is
  function shift_for(band : natural) return natural is
  begin
    return 1 + band;
  end function;

  function clamp_to(x : signed; bits : positive) return signed is
    constant HI : signed(x'length - 1 downto 0) := resize(to_signed(2 ** (bits - 1) - 1, bits + 1), x'length);
    constant LO : signed(x'length - 1 downto 0) := -HI - 1;
  begin
    if x > HI then
      return HI;
    elsif x < LO then
      return LO;
    end if;
    return x;
  end function;
end package body bank_pkg;
