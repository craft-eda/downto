library ieee;
use ieee.std_logic_1164.all;

entity gpio_port is
  generic (WIDTH : positive := 8);
  port (
    clk  : in  std_ulogic;
    we   : in  std_ulogic;
    din  : in  std_ulogic_vector(WIDTH - 1 downto 0);
    pins : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity gpio_port;

architecture rtl of gpio_port is
begin
  process (clk) is
  begin
    if rising_edge(clk) and we = '1' then
      pins <= din;
    end if;
  end process;
end architecture rtl;
