library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std_unsigned.all;

package irq_pkg is
  constant MAX_SOURCES : positive := 32;

  type irq_state_t is (IDLE, SERVICE, RETIRE);

  function clog2(n : positive) return natural;
  -- Index of the lowest set bit; the lowest source has the highest priority.
  function first_set(v : std_ulogic_vector) return natural;
  function encode(v : std_ulogic_vector; width : natural) return std_ulogic_vector;
end package irq_pkg;

package body irq_pkg is
  function clog2(n : positive) return natural is
    variable bits : natural := 0;
  begin
    while 2 ** bits < n loop
      bits := bits + 1;
    end loop;
    return bits;
  end function;

  function first_set(v : std_ulogic_vector) return natural is
    alias norm : std_ulogic_vector(v'length - 1 downto 0) is v;
  begin
    for i in 0 to norm'high loop
      if norm(i) = '1' then
        return i;
      end if;
    end loop;
    return 0;
  end function;

  function encode(v : std_ulogic_vector; width : natural) return std_ulogic_vector is
  begin
    return to_slv(first_set(v), width);
  end function;
end package body irq_pkg;
