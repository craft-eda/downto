library ieee;
use ieee.std_logic_1164.all;

entity led_driver is
  generic (COUNT : positive := 4);
  port (
    clk     : in  std_ulogic;
    buttons : in  std_ulogic_vector(COUNT - 1 downto 0);
    leds    : out bit_vector(COUNT - 1 downto 0)
  );
end entity led_driver;

architecture rtl of led_driver is
  signal latched : std_ulogic_vector(COUNT - 1 downto 0) := (others => '0');
begin
  sample : process (clk) is
  begin
    if rising_edge(clk) then
      latched <= latched xor buttons;
    end if;
  end process sample;

  drive : for i in 0 to COUNT - 1 generate
    leds(i) <= latched(i);
  end generate drive;
end architecture rtl;
