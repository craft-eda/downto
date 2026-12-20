package frame_format_pkg is
  generic (
    PREAMBLE_BYTE  : bit_vector(7 downto 0) := x"55";
    PREAMBLE_COUNT : positive               := 3;
    START_BYTE     : bit_vector(7 downto 0) := x"D5";
    MAX_PAYLOAD    : positive               := 32;
    ESCAPE_BYTE    : bit_vector(7 downto 0) := x"7D"
  );

  type field_t is (PREAMBLE, START, LEN, PAYLOAD, IDLE);
  alias SOF is START [return field_t];
  alias SYNC is PREAMBLE [return field_t];

  subtype length_t is natural range 0 to MAX_PAYLOAD;
  constant HEADER_BYTES : positive := PREAMBLE_COUNT + 2;

  function header_byte(index : natural; length : length_t) return bit_vector;
  function field_at(index : natural; length : length_t) return field_t;
end package frame_format_pkg;

library ieee;
use ieee.numeric_bit.all;

package body frame_format_pkg is
  function field_at(index : natural; length : length_t) return field_t is
  begin
    if index < PREAMBLE_COUNT then
      return SYNC;
    elsif index = PREAMBLE_COUNT then
      return SOF;
    elsif index = PREAMBLE_COUNT + 1 then
      return LEN;
    elsif index < HEADER_BYTES + length then
      return PAYLOAD;
    end if;
    return IDLE;
  end function field_at;

  function header_byte(index : natural; length : length_t) return bit_vector is
  begin
    case field_at(index, length) is
      when SYNC   => return PREAMBLE_BYTE;
      when SOF    => return START_BYTE;
      when LEN    => return bit_vector(to_unsigned(length, 8));
      when others => return x"00";
    end case;
  end function header_byte;
end package body frame_format_pkg;

package default_format is new work.frame_format_pkg;

package short_format is new work.frame_format_pkg
  generic map (PREAMBLE_COUNT => 1, MAX_PAYLOAD => 8);
