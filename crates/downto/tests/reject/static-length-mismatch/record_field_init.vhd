library ieee;
use ieee.std_logic_1164.all;

package dma_desc is
  type descriptor is record
    src   : std_ulogic_vector(31 downto 0);
    dst   : std_ulogic_vector(31 downto 0);
    count : std_ulogic_vector(15 downto 0);
    flags : std_ulogic_vector(3 downto 0);
  end record;
  constant EMPTY_DESC : descriptor := (
    src   => (others => '0'),
    dst   => (others => '0'),
    count => x"0000",
    flags => "00000"
  );
end package dma_desc;

library ieee;
use ieee.std_logic_1164.all;
use work.dma_desc.all;

entity desc_reg is
  port (clk : in std_ulogic; clear : in std_ulogic; q : out descriptor);
end entity desc_reg;

architecture rtl of desc_reg is
begin
  q <= EMPTY_DESC when clear = '1' and rising_edge(clk);
end architecture rtl;
