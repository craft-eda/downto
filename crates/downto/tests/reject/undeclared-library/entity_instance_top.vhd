library ieee;
use ieee.std_logic_1164.all;

entity board_io is
  port (
    clk      : in  std_ulogic;
    led_we   : in  std_ulogic;
    led_data : in  std_ulogic_vector(7 downto 0);
    leds     : out std_ulogic_vector(7 downto 0);
    hdr_we   : in  std_ulogic;
    hdr_data : in  std_ulogic_vector(3 downto 0);
    header   : out std_ulogic_vector(3 downto 0)
  );
end entity board_io;

architecture rtl of board_io is
begin
  led_bank : entity periph.gpio_port
    generic map (WIDTH => 8)
    port map (clk => clk, we => led_we, din => led_data, pins => leds);

  header_reg : process (clk) is
  begin
    if rising_edge(clk) and hdr_we = '1' then
      header <= hdr_data;
    end if;
  end process header_reg;
end architecture rtl;
