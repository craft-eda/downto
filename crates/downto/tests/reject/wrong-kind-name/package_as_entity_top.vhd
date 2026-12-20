use work.uart_defs.all;

entity uart_clocking is
  port (
    clk     : in  bit;
    rx_tick : out bit;
    tx_tick : out bit
  );
end entity uart_clocking;

architecture rtl of uart_clocking is
begin
  rx_baud : entity work.uart_baud
    generic map (DIV => BAUD_DIV / 16)
    port map (clk => clk, tick => rx_tick);

  tx_baud : entity work.uart_defs
    generic map (DIV => BAUD_DIV)
    port map (clk => clk, tick => tx_tick);
end architecture rtl;
