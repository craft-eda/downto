library ieee;
use ieee.std_logic_1164.all;

package addr_types is
  subtype page_addr_t is std_ulogic_vector range 0 to 15;
  constant PAGE_BITS : natural := 4;
end package addr_types;

library ieee;
use ieee.std_logic_1164.all;
use work.addr_types.all;

entity page_reg is
  port (
    clk  : in  std_ulogic;
    load : in  std_ulogic;
    din  : in  std_ulogic_vector(PAGE_BITS - 1 downto 0);
    page : out std_ulogic_vector(PAGE_BITS - 1 downto 0)
  );
end entity page_reg;

architecture rtl of page_reg is
begin
  hold : process (clk) is
  begin
    if rising_edge(clk) and load = '1' then
      page <= din;
    end if;
  end process hold;
end architecture rtl;
