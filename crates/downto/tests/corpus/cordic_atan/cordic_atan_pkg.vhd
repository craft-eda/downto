-- Arctangent table and stage record for a vectoring-mode CORDIC. Angles are
-- binary: the full signed range of a WIDTH-bit word spans -pi to +pi.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;

package cordic_atan_pkg is
  type angle_table is array (natural range <>) of integer;

  function atan_table(iterations : positive; width : positive) return angle_table;
  function quarter_turn(width : positive) return integer;
  -- CORDIC gain after the given number of micro-rotations.
  function cordic_gain(iterations : positive) return real;

  -- One pipeline slot: coordinates widened by two guard bits, and the angle.
  type stage_t is record
    valid : std_ulogic;
    x     : signed(31 downto 0);
    y     : signed(31 downto 0);
    z     : signed(31 downto 0);
  end record stage_t;
  type stage_array is array (natural range <>) of stage_t;

  constant IDLE_STAGE : stage_t := (valid => '0', others => (others => '0'));

  procedure micro_rotate(variable s : inout stage_t; constant shift : in natural;
                         constant alpha : in integer);
end package cordic_atan_pkg;

package body cordic_atan_pkg is
  function atan_table(iterations : positive; width : positive) return angle_table is
    variable t : angle_table(0 to iterations - 1);
  begin
    for i in t'range loop
      t(i) := integer(round(arctan(2.0 ** (-i)) / MATH_PI * 2.0 ** (width - 1)));
    end loop;
    return t;
  end function atan_table;

  function quarter_turn(width : positive) return integer is
  begin
    return 2 ** (width - 2);
  end function quarter_turn;

  function cordic_gain(iterations : positive) return real is
    variable k : real := 1.0;
  begin
    for i in 0 to iterations - 1 loop
      k := k * sqrt(1.0 + 2.0 ** (-2 * i));
    end loop;
    return k;
  end function cordic_gain;

  procedure micro_rotate(variable s : inout stage_t; constant shift : in natural;
                         constant alpha : in integer) is
    constant xs : signed(31 downto 0) := shift_right(s.x, shift);
    constant ys : signed(31 downto 0) := shift_right(s.y, shift);
  begin
    if s.y(s.y'left) = '0' then
      s.x := s.x + ys;
      s.y := s.y - xs;
      s.z := s.z + alpha;
    else
      s.x := s.x - ys;
      s.y := s.y + xs;
      s.z := s.z - alpha;
    end if;
  end procedure micro_rotate;
end package body cordic_atan_pkg;
