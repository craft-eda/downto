library ieee;
use ieee.std_logic_1164.all;

package defaults is
  constant ALL_ZERO : std_ulogic_vector := (others => '0');
  function is_idle(v : std_ulogic_vector) return boolean;
end package defaults;

package body defaults is
  function is_idle(v : std_ulogic_vector) return boolean is
  begin
    return v = ALL_ZERO(v'length - 1 downto 0);
  end function;
end package body defaults;

library ieee;
use ieee.std_logic_1164.all;
use work.defaults.all;

entity idle_detect is
  port (bus_in : in std_ulogic_vector(7 downto 0); idle : out boolean);
end entity idle_detect;

architecture rtl of idle_detect is
begin
  idle <= is_idle(bus_in);
end architecture rtl;
