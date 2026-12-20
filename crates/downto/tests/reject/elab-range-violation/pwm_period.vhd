library ieee;
use ieee.std_logic_1164.all;

entity pwm is
  generic (PERIOD : positive range 4 to 4096 := 256);
  port (
    clk  : in  std_ulogic;
    duty : in  natural range 0 to PERIOD;
    pwm  : out std_ulogic
  );
end entity pwm;

architecture rtl of pwm is
  signal phase : natural range 0 to PERIOD - 1 := 0;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      phase <= (phase + 1) mod PERIOD;
    end if;
  end process step;
  pwm <= '1' when phase < duty else '0';
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity fan_ctrl is
  generic (CLK_MHZ : positive := 100);
  port (clk : in std_ulogic; level : in natural range 0 to 4000; drive : out std_ulogic);
end entity fan_ctrl;

architecture rtl of fan_ctrl is
begin
  -- 20 kHz PWM carrier
  carrier : entity work.pwm
    generic map (PERIOD => CLK_MHZ * 50)
    port map (clk => clk, duty => level, pwm => drive);
end architecture rtl;
