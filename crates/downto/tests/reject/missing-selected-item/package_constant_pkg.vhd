library ieee;
use ieee.std_logic_1164.all;

package bus_pkg is
  constant ADDR_BITS : positive := 12;
  constant DATA_BITS : positive := 32;
  subtype addr_t is std_ulogic_vector(ADDR_BITS - 1 downto 0);
  subtype data_t is std_ulogic_vector(DATA_BITS - 1 downto 0);
end package bus_pkg;
