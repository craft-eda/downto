library ieee;
use ieee.std_logic_1164.all;

package wb_pkg is
  type wb_master_t is record
    cyc  : std_ulogic;
    stb  : std_ulogic;
    we   : std_ulogic;
    adr  : std_ulogic_vector(15 downto 0);
    dat  : std_ulogic_vector(31 downto 0);
  end record;
end package wb_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.wb_pkg.all;

entity wb_slave is
  port (clk : in std_ulogic; m : in wb_master_t; ack : out std_ulogic);
end entity wb_slave;

architecture rtl of wb_slave is
begin
  respond : process (clk) is
  begin
    if rising_edge(clk) then
      ack <= m.cyc and m.strobe;
    end if;
  end process respond;
end architecture rtl;
