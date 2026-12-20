library ieee;
use ieee.std_logic_1164.all;

entity spi_tx_driver is
  port (
    clk  : in  std_ulogic;
    load : in  std_ulogic;
    word : in  std_ulogic_vector(15 downto 0);
    mosi : out std_ulogic
  );
end entity spi_tx_driver;

architecture rtl of spi_tx_driver is
  procedure shift_out(variable reg : inout std_ulogic_vector; signal pin : out std_ulogic) is
  begin
    pin <= reg(reg'left);
    reg := reg(reg'left - 1 downto reg'right) & '0';
  end procedure;
begin
  process (clk) is
    variable shreg : std_ulogic_vector(15 downto 0) := (others => '0');
  begin
    if rising_edge(clk) then
      if load = '1' then
        shreg := word;
      else
        mosi <= shift_out(shreg, mosi);
      end if;
    end if;
  end process;
end architecture rtl;
