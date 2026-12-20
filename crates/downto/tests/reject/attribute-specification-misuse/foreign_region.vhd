library ieee;
use ieee.std_logic_1164.all;

entity uart_pins is
  port (
    clk : in  std_ulogic;
    rxd : in  std_ulogic;
    txd : out std_ulogic
  );
end entity uart_pins;

architecture rtl of uart_pins is
  attribute io_standard : string;
  signal rx_meta : std_ulogic_vector(1 downto 0) := "11";
  attribute io_standard of rxd : signal is "LVCMOS33";
begin
  sample : process (clk) is
  begin
    if rising_edge(clk) then
      rx_meta <= rx_meta(0) & rxd;
    end if;
  end process sample;
  txd <= rx_meta(1);
end architecture rtl;
