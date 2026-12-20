library ieee;
use ieee.std_logic_1164.all;

package adder_pkg is
  type word_array is array (natural range <>) of std_ulogic_vector;

  function clog2(n : positive) return natural;
  function sum_width(count, width : positive) return positive;
end package adder_pkg;

package body adder_pkg is
  function clog2(n : positive) return natural is
  begin
    if n <= 1 then
      return 0;
    end if;
    return 1 + clog2((n + 1) / 2);
  end function clog2;

  function sum_width(count, width : positive) return positive is
  begin
    return width + clog2(count);
  end function sum_width;
end package body adder_pkg;
