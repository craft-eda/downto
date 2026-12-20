library ieee;
use ieee.std_logic_1164.all;

package axi_types is
  subtype word_t is std_ulogic_vector(31 downto 0);
  subtype strb_t is std_ulogic_vector(3 downto 0);
end package axi_types;

library ieee;
use ieee.std_logic_1164.all;

package apb_types is
  subtype word_t is std_ulogic_vector(31 downto 0);
  subtype paddr_t is std_ulogic_vector(11 downto 0);
end package apb_types;
