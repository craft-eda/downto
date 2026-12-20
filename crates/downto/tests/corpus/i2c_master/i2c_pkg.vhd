-- Shared definitions for a byte-oriented I2C controller and its bus model.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package i2c_pkg is
  type i2c_cmd_t is (CMD_IDLE, CMD_START, CMD_WRITE, CMD_READ, CMD_STOP);

  -- Condition seen on the bus by a passive observer.
  type bus_cond_t is (COND_DATA, COND_STOP, COND_RESTART);

  subtype byte_t is std_ulogic_vector(7 downto 0);
  type byte_array_t is array (natural range <>) of byte_t;

  -- A transfer request as queued by a testbench or a sequencer.
  type i2c_request_t is record
    cmd  : i2c_cmd_t;
    data : byte_t;
    ack  : std_ulogic;  -- for reads: '0' acknowledges, '1' ends the burst
  end record i2c_request_t;
  type i2c_program_t is array (natural range <>) of i2c_request_t;

  constant NOP_REQUEST : i2c_request_t := (cmd => CMD_IDLE, data => (others => '0'), ack => '1');

  -- Phase of one bit slot. Each slot lasts four ticks of the divided clock.
  type phase_t is (P0, P1, P2, P3);

  function address_byte(address : natural range 0 to 127; read : boolean) return byte_t;
  function cmd_name(cmd : i2c_cmd_t) return string;
  function is_transfer(cmd : i2c_cmd_t) return boolean;
  function divider_width(div : positive) return positive;
end package i2c_pkg;

package body i2c_pkg is
  function address_byte(address : natural range 0 to 127; read : boolean) return byte_t is
    variable result : byte_t;
  begin
    result(7 downto 1) := std_ulogic_vector(to_unsigned(address, 7));
    result(0) := '1' when read else '0';
    return result;
  end function address_byte;

  function cmd_name(cmd : i2c_cmd_t) return string is
  begin
    case cmd is
      when CMD_IDLE  => return "idle";
      when CMD_START => return "start";
      when CMD_WRITE => return "write";
      when CMD_READ  => return "read";
      when CMD_STOP  => return "stop";
    end case;
  end function cmd_name;

  function is_transfer(cmd : i2c_cmd_t) return boolean is
  begin
    return cmd = CMD_WRITE or cmd = CMD_READ;
  end function is_transfer;

  function divider_width(div : positive) return positive is
    variable width : positive := 1;
  begin
    while 2 ** width <= div loop
      width := width + 1;
    end loop;
    return width;
  end function divider_width;
end package body i2c_pkg;

context i2c_context is
  library ieee;
  use ieee.std_logic_1164.all;
  use ieee.numeric_std.all;
  library i2c_lib;
  use i2c_lib.i2c_pkg.all;
end context i2c_context;
