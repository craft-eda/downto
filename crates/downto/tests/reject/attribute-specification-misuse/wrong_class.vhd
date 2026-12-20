library ieee;
use ieee.std_logic_1164.all;

entity pad_ring is
  port (
    clk_pad : in  std_ulogic;
    led_pad : out std_ulogic_vector(3 downto 0)
  );
end entity pad_ring;

architecture rtl of pad_ring is
  attribute pin_number : string;
  signal blink : std_ulogic_vector(3 downto 0) := "0001";
  attribute pin_number of blink : constant is "A1";
begin
  rotate : process (clk_pad) is
  begin
    if rising_edge(clk_pad) then
      blink <= blink(2 downto 0) & blink(3);
    end if;
  end process rotate;
  led_pad <= blink;
end architecture rtl;
