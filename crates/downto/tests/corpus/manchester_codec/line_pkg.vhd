-- Line-coding units and constants for an IEEE 802.3 style Manchester
-- link: a frequency type, the preamble and start-of-frame delimiter.
library ieee;
use ieee.std_logic_1164.all;

package line_pkg is
  type frequency is range 0 to integer'high
    units
      Hz;
      kHz = 1000 Hz;
      MHz = 1000 kHz;
    end units frequency;

  function period(f : frequency) return time;

  subtype byte_t is std_ulogic_vector(7 downto 0);
  type byte_array_t is array (natural range <>) of byte_t;

  constant PREAMBLE_BYTE  : byte_t := x"55";
  constant SFD_BYTE       : byte_t := x"D5";
  constant PREAMBLE_BYTES : positive := 3;

  -- First half of a Manchester bit is the complement of the bit, the second
  -- half the bit itself: '0' falls in mid-bit, '1' rises.
  function first_half(b : std_ulogic) return std_ulogic;
end package line_pkg;

package body line_pkg is
  function period(f : frequency) return time is
  begin
    return 1 sec / (f / 1 Hz);
  end function period;

  function first_half(b : std_ulogic) return std_ulogic is
  begin
    return not b;
  end function first_half;
end package body line_pkg;
