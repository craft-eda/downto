library ieee;
use ieee.std_logic_1164.all;

package regfile_types is
  type word_array is array (natural range <>) of std_ulogic_vector(31 downto 0);
end package regfile_types;

library ieee;
use ieee.std_logic_1164.all;
use work.regfile_types.all;

entity half_regs is
  port (
    clk   : in  std_ulogic;
    we    : in  std_ulogic;
    sel   : in  natural range 0 to 3;
    wdata : in  std_ulogic_vector(15 downto 0)
  );
end entity half_regs;

architecture rtl of half_regs is
  signal regs : word_array(0 to 3)(15 downto 0);
begin
  write : process (clk) is
  begin
    if rising_edge(clk) and we = '1' then
      regs(sel)(15 downto 0) <= wdata;
    end if;
  end process write;
end architecture rtl;
