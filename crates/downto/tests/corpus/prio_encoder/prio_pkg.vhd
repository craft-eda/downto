library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package prio_pkg is
  function clog2(n : positive) return natural;
  function index_width(n : positive) return positive;
  function isolate_lowest(v : std_ulogic_vector) return std_ulogic_vector;
  function lowest_set(v : std_ulogic_vector) return integer;
end package prio_pkg;

package body prio_pkg is
  function clog2(n : positive) return natural is
  begin
    if n = 1 then
      return 0;
    else
      return clog2((n + 1) / 2) + 1;
    end if;
  end function clog2;

  function index_width(n : positive) return positive is
  begin
    return maximum(clog2(n), 1);
  end function index_width;

  -- Two's complement trick: x and -x keeps only the lowest set bit.
  function isolate_lowest(v : std_ulogic_vector) return std_ulogic_vector is
    constant x : unsigned(v'length - 1 downto 0) := unsigned(v);
  begin
    return std_ulogic_vector(x and (not x + 1));
  end function isolate_lowest;

  function lowest_set(v : std_ulogic_vector) return integer is
    alias bits : std_ulogic_vector(v'length - 1 downto 0) is v;
  begin
    for i in bits'reverse_range loop
      if bits(i) = '1' then
        return i;
      end if;
    end loop;
    return -1;
  end function lowest_set;
end package body prio_pkg;
