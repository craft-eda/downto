-- Echo terminal: detects the baud rate from a sync character, then sends
-- back every received character in upper case.
library ieee;
use ieee.std_logic_1164.all;
library uart_lib;
use uart_lib.uart_pkg.all;

entity uart_echo is
  generic (
    PARITY : parity_t := PARITY_NONE
  );
  port (
    clk          : in  std_ulogic;
    rst          : in  std_ulogic;
    rx_pin       : in  std_ulogic;
    tx_pin       : out std_ulogic;
    locked       : out std_ulogic;
    divisor      : out divisor_t;
    errors       : out natural
  );
end entity uart_echo;

architecture rtl of uart_echo is
  signal rx_sync      : std_ulogic_vector(1 downto 0) := "11";
  signal rx_line      : std_ulogic;
  signal lock         : std_ulogic;
  signal div          : divisor_t;
  signal rx_data      : byte_t;
  signal rx_valid     : std_ulogic;
  signal parity_error : std_ulogic;
  signal frame_error  : std_ulogic;
  signal tx_data      : byte_t := x"00";
  signal tx_start     : std_ulogic := '0';
  signal tx_busy      : std_ulogic;
  signal n_errors     : natural := 0;
begin
  rx_line <= rx_sync(1);
  locked  <= lock;
  divisor <= div;
  errors  <= n_errors;

  synchroniser : process (clk) is
  begin
    if rising_edge(clk) then
      rx_sync <= rx_sync(0) & rx_pin;
    end if;
  end process synchroniser;

  detector : entity uart_lib.autobaud
    port map (clk => clk, rst => rst, rx => rx_line, divisor => div, locked => lock);

  receiver : entity uart_lib.uart_rx
    generic map (PARITY => PARITY)
    port map (clk => clk, rst => rst, enable => lock, divisor => div, rx => rx_line,
              data => rx_data, valid => rx_valid, parity_error => parity_error,
              frame_error => frame_error);

  transmitter : entity uart_lib.uart_tx
    generic map (PARITY => PARITY)
    port map (clk => clk, rst => rst, divisor => div, data => tx_data, start => tx_start,
              busy => tx_busy, tx => tx_pin);

  -- Characters arrive no faster than they can be sent back, so a single
  -- holding register suffices.
  echo : process (clk) is
  begin
    if rising_edge(clk) then
      tx_start <= '0';
      if rx_valid = '1' then
        tx_data  <= to_byte(upper(to_char(rx_data)));
        tx_start <= '1';
      end if;
      if parity_error = '1' or frame_error = '1' then
        n_errors <= n_errors + 1;
      end if;
    end if;
  end process echo;
end architecture rtl;
