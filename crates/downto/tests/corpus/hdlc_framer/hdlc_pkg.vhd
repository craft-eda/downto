-- HDLC framing: flag, zero-bit stuffing and the 16-bit frame check
-- sequence of ITU-T X.25 (reflected polynomial 0x8408, initial 0xFFFF,
-- transmitted complemented, least significant bit first).
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package hdlc_pkg is
  subtype byte_t is std_ulogic_vector(7 downto 0);
  subtype fcs_t is std_ulogic_vector(15 downto 0);

  constant FLAG      : byte_t := x"7E";
  constant FCS_INIT  : fcs_t  := x"FFFF";
  constant FCS_GOOD  : fcs_t  := x"F0B8";  -- residue over data and FCS
  constant POLY      : fcs_t  := x"8408";
  constant MAX_ONES  : positive := 5;      -- a zero is stuffed after this many ones

  function fcs_bit(fcs : fcs_t; b : std_ulogic) return fcs_t;
  function fcs_byte(fcs : fcs_t; byte : byte_t) return fcs_t;

  type byte_array_t is array (natural range <>) of byte_t;
  function fcs_of(bytes : byte_array_t) return fcs_t;
end package hdlc_pkg;

package body hdlc_pkg is
  function fcs_bit(fcs : fcs_t; b : std_ulogic) return fcs_t is
    variable shifted : fcs_t := '0' & fcs(15 downto 1);
  begin
    if (fcs(0) xor b) = '1' then
      return shifted xor POLY;
    end if;
    return shifted;
  end function fcs_bit;

  function fcs_byte(fcs : fcs_t; byte : byte_t) return fcs_t is
    variable result : fcs_t := fcs;
  begin
    for i in byte'reverse_range loop
      result := fcs_bit(result, byte(i));
    end loop;
    return result;
  end function fcs_byte;

  function fcs_of(bytes : byte_array_t) return fcs_t is
    variable result : fcs_t := FCS_INIT;
  begin
    for i in bytes'range loop
      result := fcs_byte(result, bytes(i));
    end loop;
    return not result;
  end function fcs_of;
end package body hdlc_pkg;
