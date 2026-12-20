library ieee;
use ieee.std_logic_1164.all;

entity status_leds is
  generic (LED_COUNT : positive := 4);
  port (
    clk   : in  std_ulogic;
    ready : in  std_ulogic;
    error : in  std_ulogic;
    leds  : out std_ulogic_vector(LED_COUNT - 1 downto 0)
  );
end entity status_leds;

architecture rtl of status_leds is
  constant OFF : std_ulogic := '0';
  signal blink : std_ulogic := '0';
begin
  toggle : process (clk) is
  begin
    if rising_edge(clk) then
      blink <= not blink;
    end if;
  end process toggle;

  OFF <= ready;
  leds(1) <= error and blink;
  spare : for i in 2 to LED_COUNT - 1 generate
    leds(i) <= OFF;
  end generate spare;
end architecture rtl;
