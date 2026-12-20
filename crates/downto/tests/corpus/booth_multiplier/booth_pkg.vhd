-- Radix-4 Booth recoding: each overlapping triple of multiplier bits selects
-- a digit in -2 .. 2 that scales the multiplicand.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package booth_pkg is
  subtype booth_digit is integer range -2 to 2;
  type digit_array is array (natural range <>) of booth_digit;

  function encode(triple : std_ulogic_vector(2 downto 0)) return booth_digit;
  function recode(multiplier : signed) return digit_array;
  -- Multiplicand times digit, sign-extended to width.
  function partial(multiplicand : signed; d : booth_digit; width : positive) return signed;
  function digits_image(d : digit_array) return string;

  attribute algorithm : string;
end package booth_pkg;

package body booth_pkg is
  function encode(triple : std_ulogic_vector(2 downto 0)) return booth_digit is
    variable d : booth_digit;
  begin
    with triple select d :=
       0 when "000" | "111",
       1 when "001" | "010",
       2 when "011",
      -2 when "100",
      -1 when "101" | "110",
       0 when others;
    return d;
  end function encode;

  function recode(multiplier : signed) return digit_array is
    constant N    : positive := multiplier'length;
    constant DIGS : positive := (N + 1) / 2;
    -- One extra sign bit for odd widths and a zero below the LSB.
    variable ext  : std_ulogic_vector(2 * DIGS downto 0);
    variable r    : digit_array(0 to DIGS - 1);
  begin
    ext := std_ulogic_vector(resize(multiplier, 2 * DIGS)) & '0';
    for i in r'range loop
      r(i) := encode(ext(2 * i + 2 downto 2 * i));
    end loop;
    return r;
  end function recode;

  function partial(multiplicand : signed; d : booth_digit; width : positive) return signed is
    constant M : signed(width - 1 downto 0) := resize(multiplicand, width);
  begin
    case d is
      when 0  => return to_signed(0, width);
      when 1  => return M;
      when -1 => return -M;
      when 2  => return shift_left(M, 1);
      when -2 => return -shift_left(M, 1);
    end case;
  end function partial;

  function digits_image(d : digit_array) return string is
    variable s : string(1 to 3 * d'length);
    variable k : positive := 1;
  begin
    -- Most significant digit first.
    for i in d'reverse_range loop
      s(k to k + 2) := integer'image(d(i)) & " " when d(i) < 0 else
                       " " & integer'image(d(i)) & " ";
      k := k + 3;
    end loop;
    return s;
  end function digits_image;
end package body booth_pkg;
