library ieee;
use ieee.std_logic_1164.all;

package ones_pkg is
  function count_ones(v : bit_vector) return natural;
  function count_ones(v : std_ulogic_vector) return natural;
end package ones_pkg;

package body ones_pkg is
  function count_ones(v : bit_vector) return natural is
    variable n : natural := 0;
  begin
    for i in v'range loop
      if v(i) = '1' then n := n + 1; end if;
    end loop;
    return n;
  end function;

  function count_ones(v : std_ulogic_vector) return natural is
  begin
    return count_ones(to_bitvector(v));
  end function;
end package body ones_pkg;

use work.ones_pkg.all;

entity ones_check is
end entity ones_check;

architecture sim of ones_check is
  constant WEIGHT : natural := count_ones("10110010");
begin
  assert WEIGHT = 4 severity failure;
end architecture sim;
