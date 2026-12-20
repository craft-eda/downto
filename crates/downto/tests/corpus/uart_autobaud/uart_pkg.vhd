-- Asynchronous serial framing options shared by the receiver, transmitter
-- and baud-rate detector.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package uart_pkg is
  subtype byte_t is std_ulogic_vector(7 downto 0);
  type parity_t is (PARITY_NONE, PARITY_EVEN, PARITY_ODD);

  -- The detector measures this character: its falling edges are two bit
  -- times apart.
  constant SYNC_CHAR  : character := 'U';
  constant SYNC_EDGES : positive := 5;  -- falling edges spanning 8 bit times

  subtype divisor_t is natural range 0 to 2 ** 16 - 1;

  function parity_of(byte : byte_t; kind : parity_t) return std_ulogic;
  function frame_bits(kind : parity_t) return positive;
  function to_byte(c : character) return byte_t;
  function to_char(b : byte_t) return character;
  function upper(c : character) return character;
end package uart_pkg;

package body uart_pkg is
  function parity_of(byte : byte_t; kind : parity_t) return std_ulogic is
  begin
    case kind is
      when PARITY_NONE => return '0';
      when PARITY_EVEN => return xor byte;
      when PARITY_ODD  => return not (xor byte);
    end case;
  end function parity_of;

  -- Data bits plus the optional parity bit.
  function frame_bits(kind : parity_t) return positive is
  begin
    if kind = PARITY_NONE then
      return 8;
    end if;
    return 9;
  end function frame_bits;

  function to_byte(c : character) return byte_t is
  begin
    return std_ulogic_vector(to_unsigned(character'pos(c), 8));
  end function to_byte;

  function to_char(b : byte_t) return character is
  begin
    return character'val(to_integer(unsigned(b)));
  end function to_char;

  function upper(c : character) return character is
  begin
    case c is
      when 'a' to 'z' => return character'val(character'pos(c) - 32);
      when others     => return c;
    end case;
  end function upper;
end package body uart_pkg;
