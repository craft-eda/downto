-- Register-file SPI target: command encoding and helpers shared by the
-- target and its testbench.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package spi_pkg is
  subtype byte_t is std_ulogic_vector(7 downto 0);
  type byte_array_t is array (natural range <>) of byte_t;

  constant REG_COUNT : positive := 8;
  subtype reg_index_t is natural range 0 to REG_COUNT - 1;
  subtype reg_file_t is byte_array_t(0 to REG_COUNT - 1);

  constant DEVICE_ID   : byte_t := x"5D";
  constant STATUS_BYTE : byte_t := x"A1";

  -- Command byte, matched with don't-care bits:
  --   1 1 1 1 1 1 1 1  read the device identifier
  --   1 0 - - - a a a  read a burst starting at register a
  --   0 0 - - - a a a  write a burst starting at register a
  --   0 1 0 1 - - - -  clear every register
  constant CMD_READ_ID : byte_t := "11111111";
  constant CMD_READ    : byte_t := "10------";
  constant CMD_WRITE   : byte_t := "00------";
  constant CMD_CLEAR   : byte_t := "0101----";

  type spi_state_t is (ST_COMMAND, ST_READ, ST_WRITE, ST_ID, ST_IGNORE);

  -- Clock polarity and phase of an SPI mode number.
  function cpol(mode : natural range 0 to 3) return std_ulogic;
  function cpha(mode : natural range 0 to 3) return std_ulogic;

  function read_cmd(reg : reg_index_t) return byte_t;
  function write_cmd(reg : reg_index_t) return byte_t;
  function reg_field(cmd : byte_t) return reg_index_t;
end package spi_pkg;

package body spi_pkg is
  function cpol(mode : natural range 0 to 3) return std_ulogic is
  begin
    case mode is
      when 0 | 1 => return '0';
      when 2 | 3 => return '1';
    end case;
  end function cpol;

  function cpha(mode : natural range 0 to 3) return std_ulogic is
  begin
    if mode mod 2 = 1 then
      return '1';
    else
      return '0';
    end if;
  end function cpha;

  function read_cmd(reg : reg_index_t) return byte_t is
  begin
    return "10000" & std_ulogic_vector(to_unsigned(reg, 3));
  end function read_cmd;

  function write_cmd(reg : reg_index_t) return byte_t is
  begin
    return "00000" & std_ulogic_vector(to_unsigned(reg, 3));
  end function write_cmd;

  function reg_field(cmd : byte_t) return reg_index_t is
  begin
    return to_integer(unsigned(cmd(2 downto 0)));
  end function reg_field;
end package body spi_pkg;
