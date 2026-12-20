-- Command encoding and the operation list of a character LCD controller
-- (HD44780-style instruction set, 8-bit bus).
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package lcd_pkg is
  subtype byte_t is std_ulogic_vector(7 downto 0);

  type instr_t is (i_invalid, i_clear, i_home, i_entry, i_display, i_shift, i_function,
                   i_cgram, i_ddram);

  -- How long the controller waits after an operation.
  type delay_t is (d_power, d_short, d_long);

  type op_t is record
    rs    : std_ulogic;  -- '0' instruction, '1' data
    data  : byte_t;
    delay : delay_t;
  end record op_t;

  type op_list_t is array (natural range <>) of op_t;

  constant FUNCTION_SET : byte_t := x"38";  -- 8-bit bus, two lines, 5x8 font
  constant DISPLAY_OFF  : byte_t := x"08";
  constant DISPLAY_ON   : byte_t := x"0C";
  constant CLEAR        : byte_t := x"01";
  constant ENTRY_INC    : byte_t := x"06";
  constant LINE2_ADDR   : byte_t := x"C0";

  function classify (b : byte_t) return instr_t;
  function program (line1, line2 : string) return op_list_t;
  function to_byte (c : character) return byte_t;
end package lcd_pkg;

package body lcd_pkg is
  function classify (b : byte_t) return instr_t is
  begin
    case? b is
      when "1-------" => return i_ddram;
      when "01------" => return i_cgram;
      when "001-----" => return i_function;
      when "0001----" => return i_shift;
      when "00001---" => return i_display;
      when "000001--" => return i_entry;
      when "0000001-" => return i_home;
      when "00000001" => return i_clear;
      when others     => return i_invalid;
    end case?;
  end function classify;

  function to_byte (c : character) return byte_t is
  begin
    return std_ulogic_vector(to_unsigned(character'pos(c), 8));
  end function to_byte;

  function program (line1, line2 : string) return op_list_t is
    constant INIT  : op_list_t := (
      ('0', FUNCTION_SET, d_power),
      ('0', FUNCTION_SET, d_short),
      ('0', FUNCTION_SET, d_short),
      ('0', DISPLAY_OFF, d_short),
      ('0', CLEAR, d_long),
      ('0', ENTRY_INC, d_short),
      ('0', DISPLAY_ON, d_short));
    variable ops : op_list_t(0 to INIT'length + line1'length + line2'length);
    variable n   : natural := 0;
  begin
    ops(0 to INIT'length - 1) := INIT;
    n := INIT'length;
    for i in line1'range loop
      ops(n) := (rs => '1', data => to_byte(line1(i)), delay => d_short);
      n := n + 1;
    end loop;
    ops(n) := (rs => '0', data => LINE2_ADDR, delay => d_short);
    n := n + 1;
    for i in line2'range loop
      ops(n) := (rs => '1', data => to_byte(line2(i)), delay => d_short);
      n := n + 1;
    end loop;
    return ops;
  end function program;
end package body lcd_pkg;
