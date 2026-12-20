library ieee;
use ieee.std_logic_1164.all;

package backplane_pkg is
  -- Backplane-wide error line, asserted by the chassis monitor.
  signal bus_error : std_ulogic := '0';

  type bus_phase_t is (IDLE, ADDRESS, DATA, TURNAROUND);

  -- Several masters may record ownership; the highest id wins a tie.
  function highest(ids : integer_vector) return integer;
  subtype owner_t is highest integer;

  type word_array is array (natural range <>) of std_ulogic_vector(7 downto 0);

  function next_phase(p : bus_phase_t) return bus_phase_t;
end package backplane_pkg;

package body backplane_pkg is
  function highest(ids : integer_vector) return integer is
    variable result : integer := -1;
  begin
    for i in ids'range loop
      if ids(i) > result then
        result := ids(i);
      end if;
    end loop;
    return result;
  end function;

  function next_phase(p : bus_phase_t) return bus_phase_t is
  begin
    if p = bus_phase_t'right then
      return bus_phase_t'left;
    end if;
    return bus_phase_t'rightof(p);
  end function;
end package body backplane_pkg;
