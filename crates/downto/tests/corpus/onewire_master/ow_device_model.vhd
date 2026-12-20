-- Behavioural 1-Wire slave with a 64-bit ROM and a nine-byte scratchpad
-- whose last byte is the CRC of the first eight.
library ieee;
use ieee.std_logic_1164.all;
use work.ow_pkg.all;

entity ow_device_model is
  generic (
    ROM   : rom_id_t;
    SCALE : positive := 8
  );
  port (
    dq       : inout std_logic := 'Z';
    resets   : out   natural := 0;
    commands : out   natural := 0
  );
end entity ow_device_model;

architecture behavioural of ow_device_model is
  constant MICRO         : time := 1 us / SCALE;
  constant RESET_MIN  : time := 240 * MICRO;
  constant SAMPLE_AT  : time := 30 * MICRO;
  constant HOLD_ZERO  : time := 30 * MICRO;
  constant PRESENCE_WAIT : time := 30 * MICRO;
  constant PRESENCE_LEN  : time := 120 * MICRO;
begin
  device : process is
    variable scratch  : byte_array_t(0 to 8) := (x"50", x"05", x"4B", x"46", x"7F",
                                                 x"FF", x"0C", x"10", x"00");
    variable cmd      : byte_t;
    variable got_rom  : rom_id_t;
    variable byte     : byte_t;
    variable reset    : boolean;
    variable n_resets : natural := 0;
    variable n_cmds   : natural := 0;

    procedure wait_released is
    begin
      if to_x01(dq) = '0' then
        wait until to_x01(dq) = '1';
      end if;
    end procedure wait_released;

    -- Every slot starts with a falling edge; a long low pulse is a reset.
    procedure read_bit(variable b : out std_ulogic; variable was_reset : out boolean) is
      variable start : time;
    begin
      wait until to_x01(dq) = '0';
      start := now;
      wait for SAMPLE_AT;
      b := to_x01(dq);
      wait_released;
      was_reset := now - start >= RESET_MIN;
    end procedure read_bit;

    procedure write_bit(constant b : in std_ulogic; variable was_reset : out boolean) is
      variable start : time;
    begin
      wait until to_x01(dq) = '0';
      start := now;
      if b = '0' then
        dq <= '0';
        wait for HOLD_ZERO;
        dq <= 'Z';
        wait for 0 ns;
      end if;
      wait_released;
      was_reset := now - start >= RESET_MIN;
    end procedure write_bit;

    procedure read_byte(variable value : out byte_t; variable was_reset : out boolean) is
    begin
      for i in 0 to 7 loop
        read_bit(value(i), was_reset);
        exit when was_reset;
      end loop;
    end procedure read_byte;

    procedure write_byte(constant value : in byte_t; variable was_reset : out boolean) is
    begin
      for i in value'reverse_range loop
        write_bit(value(i), was_reset);
        exit when was_reset;
      end loop;
    end procedure write_byte;
  begin
    scratch(8) := crc8(scratch(0 to 7));
    -- Ignore everything until the first reset pulse.
    loop
      read_bit(byte(0), reset);
      exit when reset;
    end loop;

    session : loop
      n_resets := n_resets + 1;
      resets   <= n_resets;
      wait for PRESENCE_WAIT;
      dq <= '0';
      wait for PRESENCE_LEN;
      dq <= 'Z';

      read_byte(cmd, reset);
      next session when reset;
      n_cmds   := n_cmds + 1;
      commands <= n_cmds;

      -- ROM function.
      case cmd is
        when CMD_READ_ROM =>
          for i in ROM'range loop
            write_byte(ROM(i), reset);
            next session when reset;
          end loop;
        when CMD_MATCH_ROM | CMD_SKIP_ROM =>
          if cmd = CMD_MATCH_ROM then
            for i in got_rom'range loop
              read_byte(got_rom(i), reset);
              next session when reset;
            end loop;
          end if;
          if cmd = CMD_SKIP_ROM or got_rom = ROM then
            -- Memory function.
            read_byte(cmd, reset);
            next session when reset;
            case cmd is
              when CMD_READ_SCRATCH =>
                for i in scratch'range loop
                  write_byte(scratch(i), reset);
                  next session when reset;
                end loop;
              when CMD_WRITE_SCRATCH =>
                for i in 2 to 4 loop
                  read_byte(scratch(i), reset);
                  next session when reset;
                end loop;
                scratch(8) := crc8(scratch(0 to 7));
              when others =>
                report "unknown memory function " & to_hstring(cmd) severity warning;
            end case;
          end if;
        when others =>
          report "unknown ROM function " & to_hstring(cmd) severity warning;
      end case;

      -- Stay silent until the next reset.
      loop
        read_bit(byte(0), reset);
        exit when reset;
      end loop;
    end loop session;
  end process device;
end architecture behavioural;
