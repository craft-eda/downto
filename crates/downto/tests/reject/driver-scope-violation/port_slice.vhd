library ieee;
use ieee.std_logic_1164.all;

entity led_bank is
  port (
    clk   : in  std_ulogic;
    mode  : in  std_ulogic_vector(1 downto 0);
    leds  : out std_ulogic_vector(7 downto 0)
  );
end entity led_bank;

architecture rtl of led_bank is
  procedure show(signal bank : out std_ulogic_vector(3 downto 0);
                 pattern : std_ulogic_vector(3 downto 0)) is
  begin
    leds(3 downto 0) <= pattern;
  end procedure;
begin
  update : process (clk) is
  begin
    if rising_edge(clk) then
      case mode is
        when "00" => show(leds(3 downto 0), "0001");
        when "01" => show(leds(3 downto 0), "0011");
        when others => show(leds(3 downto 0), "1111");
      end case;
      leds(7 downto 4) <= mode & mode;
    end if;
  end process update;
end architecture rtl;
