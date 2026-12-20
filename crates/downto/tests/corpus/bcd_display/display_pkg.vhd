library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package display_pkg is
  type glyph_t is ('0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
                   'A', 'b', 'C', 'd', 'E', 'F', 'H', 'L', 'P', 'U', '-', ' ');
  type glyph_vector is array (natural range <>) of glyph_t;
  subtype segments_t is std_ulogic_vector(6 downto 0);
  type seg_table_t is array (glyph_t) of segments_t;

  --                                      gfedcba
  constant SEG_TABLE : seg_table_t := (
    '0' => "0111111", '1' => "0000110", '2' => "1011011", '3' => "1001111",
    '4' => "1100110", '5' => "1101101", '6' => "1111101", '7' => "0000111",
    '8' => "1111111", '9' => "1101111", 'A' => "1110111", 'b' => "1111100",
    'C' => "0111001", 'd' => "1011110", 'E' => "1111001", 'F' => "1110001",
    'H' => "1110110", 'L' => "0111000", 'P' => "1110011", 'U' => "0111110",
    '-' => "1000000", ' ' => "0000000");

  function decimal_digits(bits : positive) return positive;
  function to_bcd(bin : unsigned; digits : positive) return unsigned;
  function digit_glyph(d : unsigned(3 downto 0)) return glyph_t;
  function to_glyph(c : character) return glyph_t;
  function to_glyphs(s : string) return glyph_vector;
  function right_justify(s : string; width : positive) return string;
end package display_pkg;

package body display_pkg is
  function decimal_digits(bits : positive) return positive is
    variable max_value : natural := 2 ** bits - 1;
    variable digits    : positive := 1;
  begin
    while max_value >= 10 loop
      max_value := max_value / 10;
      digits := digits + 1;
    end loop;
    return digits;
  end function;

  function to_bcd(bin : unsigned; digits : positive) return unsigned is
    variable bcd : unsigned(4 * digits - 1 downto 0) := (others => '0');
    variable src : unsigned(bin'length - 1 downto 0) := bin;
  begin
    for i in src'range loop
      for d in 0 to digits - 1 loop
        if bcd(4 * d + 3 downto 4 * d) > 4 then
          bcd(4 * d + 3 downto 4 * d) := bcd(4 * d + 3 downto 4 * d) + 3;
        end if;
      end loop;
      bcd := bcd(bcd'high - 1 downto 0) & src(src'high);
      src := src(src'high - 1 downto 0) & '0';
    end loop;
    return bcd;
  end function;

  function digit_glyph(d : unsigned(3 downto 0)) return glyph_t is
  begin
    return glyph_t'val(to_integer(d));
  end function;

  function to_glyph(c : character) return glyph_t is
  begin
    case c is
      when '0' to '9' | 'A' | 'C' | 'E' | 'F' | 'H' | 'L' | 'P' | 'U' | '-' =>
        return glyph_t'value("'" & c & "'");
      when 'B' | 'b' => return 'b';
      when 'D' | 'd' => return 'd';
      when ' ' | NUL => return ' ';
      when 'a' => return 'A';
      when 'c' => return 'C';
      when 'e' => return 'E';
      when 'f' => return 'F';
      when others => return '-';
    end case;
  end function;

  function to_glyphs(s : string) return glyph_vector is
    variable result : glyph_vector(0 to s'length - 1);
  begin
    for i in result'range loop
      result(i) := to_glyph(s(s'low + i));
    end loop;
    return result;
  end function;

  function right_justify(s : string; width : positive) return string is
    variable result : string(1 to width) := (others => ' ');
  begin
    if s'length >= width then
      return s(s'right - width + 1 to s'right);
    end if;
    result(width - s'length + 1 to width) := s;
    return result;
  end function;
end package body display_pkg;
