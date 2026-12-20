library ieee;
use ieee.std_logic_1164.all;

entity led_mux is
  port (
    mode : in  std_ulogic_vector(1 downto 0);
    heartbeat, error_flag, link_up : in std_ulogic;
    led  : out std_ulogic
  );
end entity led_mux;

architecture rtl of led_mux is
begin
  with mode select
    led <= heartbeat  when "00",
           error_flag when "01",
           link_up    when "10",
           '0'        when "01",
           '0'        when others;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity led_top is
end entity led_top;

architecture sim of led_top is
  signal mode : std_ulogic_vector(1 downto 0) := "00";
  signal led  : std_ulogic;
begin
  u : entity work.led_mux port map (mode => mode, heartbeat => '1', error_flag => '0', link_up => '1', led => led);
end architecture sim;
