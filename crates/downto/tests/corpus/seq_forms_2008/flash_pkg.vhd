-- Commands, opcodes and status decoding for a serial NOR flash interface.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package flash_pkg is
  subtype byte_t is std_ulogic_vector(7 downto 0);

  type command_t is (cmd_none, cmd_wren, cmd_rdsr, cmd_rdid, cmd_read, cmd_fast_read,
                     cmd_pp, cmd_se);

  type phase_t is (idle, opcode, address, dummy, data_out, data_in, finish);

  type status_t is (ready, write_enabled, in_progress, protected_error);

  function opcode_of (c : command_t) return byte_t;
  function command_of (op : byte_t) return command_t;
  function decode_status (s : byte_t) return status_t;

  constant JEDEC_ID : std_ulogic_vector(23 downto 0) := x"EF4018";
  constant SECTOR   : positive := 4096;
  constant PAGE     : positive := 256;
end package flash_pkg;

package body flash_pkg is
  function opcode_of (c : command_t) return byte_t is
    variable op : byte_t;
  begin
    with c select op :=
      x"06" when cmd_wren,
      x"05" when cmd_rdsr,
      x"9F" when cmd_rdid,
      x"03" when cmd_read,
      x"0B" when cmd_fast_read,
      x"02" when cmd_pp,
      x"20" when cmd_se,
      x"00" when cmd_none;
    return op;
  end function opcode_of;

  function command_of (op : byte_t) return command_t is
  begin
    case? op is
      when x"06"   => return cmd_wren;
      when x"05"   => return cmd_rdsr;
      when x"9F"   => return cmd_rdid;
      when x"03"   => return cmd_read;
      when x"0B"   => return cmd_fast_read;
      when x"02"   => return cmd_pp;
      when x"20"   => return cmd_se;
      when others  => return cmd_none;
    end case?;
  end function command_of;

  -- Bit 0: write in progress, bit 1: write enable latch, bits 4..2: block
  -- protection. The choices are disjoint: any protection bit wins.
  function decode_status (s : byte_t) return status_t is
  begin
    case? s is
      when "---1----" | "---01---" | "---001--" =>
        return protected_error;
      when "---000-1" =>
        return in_progress;
      when "---00010" =>
        return write_enabled;
      when others =>
        return ready;
    end case?;
  end function decode_status;
end package body flash_pkg;
