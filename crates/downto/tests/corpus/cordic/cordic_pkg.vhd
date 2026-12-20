library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;

package cordic_pkg is
  type angle_table is array (natural range <>) of integer;

  -- Angles are binary radians: 2**(width - 1) represents pi.
  function to_brad(angle : real; width : positive) return integer;
  function atan_table(iterations, width : positive) return angle_table;
  function cordic_gain(iterations : positive) return real;
  function scaled_unit(iterations, width : positive) return integer;
end package cordic_pkg;

package body cordic_pkg is
  function to_brad(angle : real; width : positive) return integer is
  begin
    return integer(round(angle / MATH_PI * 2.0 ** (width - 1)));
  end function to_brad;

  function atan_table(iterations, width : positive) return angle_table is
    variable table : angle_table(0 to iterations - 1);
  begin
    for i in table'range loop
      table(i) := to_brad(arctan(2.0 ** (-i)), width);
    end loop;
    return table;
  end function atan_table;

  function cordic_gain(iterations : positive) return real is
    variable k : real := 1.0;
  begin
    for i in 0 to iterations - 1 loop
      k := k * sqrt(1.0 + 2.0 ** (-2 * i));
    end loop;
    return k;
  end function cordic_gain;

  function scaled_unit(iterations, width : positive) return integer is
  begin
    return integer(floor((2.0 ** (width - 2) - 1.0) / cordic_gain(iterations)));
  end function scaled_unit;
end package body cordic_pkg;
