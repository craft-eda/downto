-- 1-Wire bus definitions: slot timing at standard speed divided by a
-- common factor, ROM function commands and the Maxim CRC-8.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package ow_pkg is
  subtype byte_t is std_ulogic_vector(7 downto 0);
  type byte_array_t is array (natural range <>) of byte_t;
  subtype rom_id_t is byte_array_t(0 to 7);

  constant CMD_READ_ROM    : byte_t := x"33";
  constant CMD_MATCH_ROM   : byte_t := x"55";
  constant CMD_SKIP_ROM    : byte_t := x"CC";
  constant CMD_READ_SCRATCH  : byte_t := x"BE";
  constant CMD_WRITE_SCRATCH : byte_t := x"4E";

  -- Standard-speed times in microseconds.
  type slot_times_t is record
    reset_low       : natural;
    presence_sample : natural;
    reset_total     : natural;
    write0_low      : natural;
    write1_low      : natural;
    sample          : natural;
    slot            : natural;
  end record slot_times_t;

  constant STANDARD : slot_times_t := (
    reset_low => 480, presence_sample => 550, reset_total => 960,
    write0_low => 60, write1_low => 6, sample => 15, slot => 70);

  -- The same times in clock cycles, divided by scale.
  function in_cycles(times : slot_times_t; clocks_per_us : positive; scale : positive)
    return slot_times_t;

  function crc8(bytes : byte_array_t) return byte_t;
  function make_rom(family : byte_t; serial : byte_array_t(0 to 5)) return rom_id_t;
  function to_hex(bytes : byte_array_t) return string;
end package ow_pkg;

package body ow_pkg is
  function in_cycles(times : slot_times_t; clocks_per_us : positive; scale : positive)
    return slot_times_t is
    function c(us : natural) return natural is
    begin
      return us * clocks_per_us / scale;
    end function c;
  begin
    return (reset_low       => c(times.reset_low),
            presence_sample => c(times.presence_sample),
            reset_total     => c(times.reset_total),
            write0_low      => c(times.write0_low),
            write1_low      => c(times.write1_low),
            sample          => c(times.sample),
            slot            => c(times.slot));
  end function in_cycles;

  function crc8(bytes : byte_array_t) return byte_t is
    variable crc : byte_t := x"00";
    variable mix : std_ulogic;
  begin
    for i in bytes'range loop
      for b in 0 to 7 loop
        mix := crc(0) xor bytes(i)(b);
        crc := '0' & crc(7 downto 1);
        if mix = '1' then
          crc := crc xor x"8C";
        end if;
      end loop;
    end loop;
    return crc;
  end function crc8;

  function make_rom(family : byte_t; serial : byte_array_t(0 to 5)) return rom_id_t is
    variable rom : rom_id_t;
  begin
    rom(0)      := family;
    rom(1 to 6) := serial;
    rom(7)      := crc8(rom(0 to 6));
    return rom;
  end function make_rom;

  function to_hex(bytes : byte_array_t) return string is
    variable result : string(1 to 2 * bytes'length);
    variable pos    : positive := 1;
  begin
    for i in bytes'range loop
      result(pos to pos + 1) := to_hstring(bytes(i));
      pos := pos + 2;
    end loop;
    return result;
  end function to_hex;
end package body ow_pkg;
