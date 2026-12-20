library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.textio.all;
use work.uart_pkg.all;

entity uart_tb is
  generic (
    BAUD   : positive := 1_000_000;
    PARITY : parity_t := EVEN
  );
end entity uart_tb;

architecture sim of uart_tb is
  constant CLOCK_HZ : positive := 20_000_000;
  constant HALF     : time     := 1 sec / CLOCK_HZ / 2;
  type byte_list is array (natural range <>) of std_ulogic_vector(7 downto 0);
  constant MESSAGE : byte_list := (x"55", x"A3", x"00", x"FF", 8x"7");

  signal clk, rst       : std_ulogic := '1';
  signal tx_data        : std_ulogic_vector(7 downto 0);
  signal tx_valid       : std_ulogic := '0';
  signal tx_ready, serial : std_ulogic;
  signal rx_data        : std_ulogic_vector(7 downto 0);
  signal rx_valid       : std_ulogic;
  signal errors         : std_ulogic_vector(1 downto 0);
begin
  clk <= not clk after HALF;
  rst <= '0' after 10 * HALF;

  tx : entity work.uart_tx
    generic map (CLOCK_HZ => CLOCK_HZ, BAUD => BAUD, PARITY => PARITY, STOP => TWO)
    port map (clk => clk, rst => rst, data => tx_data, valid => tx_valid,
              ready => tx_ready, txd => serial);

  rx : entity work.uart_rx
    generic map (CLOCK_HZ, BAUD, 8, PARITY)
    port map (clk, rst, serial, rx_data, rx_valid,
              parity_err => errors(0), frame_err => errors(1));

  stimulus : process is
  begin
    wait until rst = '0';
    for i in MESSAGE'range loop
      wait until rising_edge(clk) and tx_ready = '1';
      tx_data  <= MESSAGE(i);
      tx_valid <= '1';
      wait until rising_edge(clk);
      tx_valid <= '0';
      wait until rising_edge(clk);
    end loop;
    wait;
  end process stimulus;

  monitor : process is
    variable l : line;
  begin
    for i in MESSAGE'range loop
      wait until rising_edge(clk) and rx_valid = '1';
      write(l, string'("byte "));
      write(l, i, right, 2);
      write(l, string'(": "));
      hwrite(l, rx_data);
      write(l, string'(" at "));
      write(l, now, left, 12, ns);
      writeline(output, l);
      assert rx_data = MESSAGE(i) and errors = "00"
        report "mismatch on byte " & integer'image(i) severity error;
    end loop;
    std.env.finish;
  end process monitor;
end architecture sim;
