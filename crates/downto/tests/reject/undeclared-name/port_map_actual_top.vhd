library ieee;
use ieee.std_logic_1164.all;

entity led_driver is
  port (
    clk      : in  std_ulogic;
    rx_valid : in  std_ulogic;
    tx_valid : in  std_ulogic;
    led_rx   : out std_ulogic;
    led_tx   : out std_ulogic
  );
end entity led_driver;

architecture rtl of led_driver is
  constant HOLD : positive := 5_000_000;
begin
  rx_led : entity work.pulse_stretch
    generic map (CYCLES => HOLD)
    port map (clk => clk, pulse => rx_valid, stretched => led_rx);

  tx_led : entity work.pulse_stretch
    generic map (CYCLES => HOLD)
    port map (clk => clk, pulse => data_valid, stretched => led_tx);
end architecture rtl;
