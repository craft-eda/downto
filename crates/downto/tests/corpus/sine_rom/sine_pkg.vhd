library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;

package sine_pkg is
  type sample_table is array (natural range <>) of natural;

  function quarter_wave(addr_bits, data_bits : positive) return sample_table;
  function is_monotonic(t : sample_table) return boolean;
  function table_image(t : sample_table; count : positive) return string;
end package sine_pkg;

package body sine_pkg is
  -- Samples are offset by half a step so that the mirrored quadrants tile.
  function quarter_wave(addr_bits, data_bits : positive) return sample_table is
    constant ENTRIES : positive := 2 ** (addr_bits - 2);
    constant SCALE   : real := 2.0 ** (data_bits - 1) - 1.0;
    variable table   : sample_table(0 to ENTRIES - 1);
  begin
    for i in table'range loop
      table(i) := integer(round(SCALE * sin(MATH_PI_OVER_2 * (real(i) + 0.5) / real(ENTRIES))));
    end loop;
    return table;
  end function quarter_wave;

  function is_monotonic(t : sample_table) return boolean is
  begin
    for i in t'low + 1 to t'high loop
      if t(i) < t(i - 1) then
        return false;
      end if;
    end loop;
    return true;
  end function is_monotonic;

  function table_image(t : sample_table; count : positive) return string is
  begin
    if count = 1 or t'length = 1 then
      return integer'image(t(t'low));
    end if;
    return integer'image(t(t'low)) & ", " & table_image(t(t'low + 1 to t'high), count - 1);
  end function table_image;
end package body sine_pkg;
