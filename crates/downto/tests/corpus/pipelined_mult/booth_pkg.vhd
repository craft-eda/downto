library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package booth_pkg is
  subtype booth_digit is integer range -2 to 2;

  type stage_t is record
    valid : std_ulogic;
    tag   : std_ulogic_vector;
    a     : signed;
    b     : signed;
    acc   : signed;
  end record stage_t;
  type stage_array is array (natural range <>) of stage_t;

  function digit_count(width : positive) return positive;
  function digit(b : signed; j : natural) return booth_digit;
  function partial_product(a : signed; d : booth_digit; j : natural; width : positive) return signed;
  function digits_per_stage(width, latency : positive) return positive;
end package booth_pkg;

package body booth_pkg is
  function digit_count(width : positive) return positive is
  begin
    return (width + 1) / 2;
  end function digit_count;

  -- Radix-4 recoding of bits 2j+1, 2j and 2j-1 with sign extension past the top.
  function digit(b : signed; j : natural) return booth_digit is
    alias bn : signed(b'length - 1 downto 0) is b;
    function bit_at(i : integer) return integer is
    begin
      if i < 0 then
        return 0;
      elsif i > bn'high then
        return std_ulogic'pos(bn(bn'high)) - std_ulogic'pos('0');
      else
        return std_ulogic'pos(bn(i)) - std_ulogic'pos('0');
      end if;
    end function bit_at;
  begin
    return -2 * bit_at(2 * j + 1) + bit_at(2 * j) + bit_at(2 * j - 1);
  end function digit;

  function partial_product(a : signed; d : booth_digit; j : natural; width : positive) return signed is
    variable pp : signed(width - 1 downto 0);
  begin
    case d is
      when 0      => pp := (others => '0');
      when 1      => pp := resize(a, width);
      when -1     => pp := -resize(a, width);
      when 2      => pp := shift_left(resize(a, width), 1);
      when -2     => pp := -shift_left(resize(a, width), 1);
    end case;
    return shift_left(pp, 2 * j);
  end function partial_product;

  function digits_per_stage(width, latency : positive) return positive is
  begin
    return (digit_count(width) + latency - 1) / latency;
  end function digits_per_stage;
end package body booth_pkg;
