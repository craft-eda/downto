library ieee;
use ieee.std_logic_1164.all;

package bus_model is
  constant SETUP : time := 2 ns;
  function sample(bus_value : std_ulogic_vector) return std_ulogic_vector;
  procedure drive(signal bus_out : out std_ulogic_vector; value : std_ulogic_vector);
end package bus_model;

package body bus_model is
  function sample(bus_value : std_ulogic_vector) return std_ulogic_vector is
    variable copy : std_ulogic_vector(bus_value'range);
  begin
    wait for SETUP;
    copy := to_x01(bus_value);
    return copy;
  end function;

  procedure drive(signal bus_out : out std_ulogic_vector; value : std_ulogic_vector) is
  begin
    bus_out <= value;
    wait for SETUP;
  end procedure;
end package body bus_model;
