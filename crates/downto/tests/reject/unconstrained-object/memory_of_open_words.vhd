library ieee;
use ieee.std_logic_1164.all;

package mem_types is
  type word_array is array (natural range <>) of std_ulogic_vector;
end package mem_types;

library ieee;
use ieee.std_logic_1164.all;
use work.mem_types.all;

entity scratch_ram is
  port (
    clk   : in  std_ulogic;
    we    : in  std_ulogic;
    addr  : in  natural range 0 to 15;
    wdata : in  std_ulogic_vector(15 downto 0);
    rdata : out std_ulogic_vector(15 downto 0)
  );
end entity scratch_ram;

architecture rtl of scratch_ram is
  signal mem : word_array(0 to 15);
begin
  access_port : process (clk) is
  begin
    if rising_edge(clk) then
      if we = '1' then
        mem(addr) <= wdata;
      end if;
      rdata <= mem(addr);
    end if;
  end process access_port;
end architecture rtl;
