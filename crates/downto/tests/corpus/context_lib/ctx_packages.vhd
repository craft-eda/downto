library ieee;
use ieee.std_logic_1164.all;

package bits_pkg is
  use ieee.numeric_std.unsigned;

  function popcount(v : std_ulogic_vector) return natural;
  function reverse(v : std_ulogic_vector) return std_ulogic_vector;
  function to_gray(v : unsigned) return unsigned;
end package bits_pkg;

package body bits_pkg is
  use ieee.numeric_std.all;

  function popcount(v : std_ulogic_vector) return natural is
    variable n : natural := 0;
  begin
    for i in v'range loop
      if v(i) = '1' then
        n := n + 1;
      end if;
    end loop;
    return n;
  end function;

  function reverse(v : std_ulogic_vector) return std_ulogic_vector is
    variable r : std_ulogic_vector(v'reverse_range);
  begin
    for i in v'range loop
      r(i) := v(v'left + v'right - i);
    end loop;
    return r;
  end function;

  function to_gray(v : unsigned) return unsigned is
  begin
    return v xor shift_right(v, 1);
  end function;
end package body bits_pkg;

package units_pkg is
  type frequency is range 0 to integer'high
    units
      Hz;
      kHz = 1000 Hz;
      MHz = 1000 kHz;
    end units;

  function period_of(f : frequency) return time;
  function cycles_for(f : frequency; duration : time) return natural;
end package units_pkg;

package body units_pkg is
  function period_of(f : frequency) return time is
  begin
    return 1 sec / (f / Hz);
  end function;

  function cycles_for(f : frequency; duration : time) return natural is
  begin
    return (duration / period_of(f));
  end function;
end package body units_pkg;
