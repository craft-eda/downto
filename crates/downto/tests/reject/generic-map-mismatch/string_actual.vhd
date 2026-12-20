library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity pwm_gen is
  generic (PERIOD : positive := 100);
  port (
    clk  : in  std_ulogic;
    duty : in  natural range 0 to 100;
    pwm  : out std_ulogic
  );
end entity pwm_gen;

architecture rtl of pwm_gen is
  signal phase : natural range 0 to PERIOD - 1 := 0;
begin
  count : process (clk) is
  begin
    if rising_edge(clk) then
      phase <= (phase + 1) mod PERIOD;
    end if;
  end process count;
  pwm <= '1' when phase * 100 < duty * PERIOD else '0';
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity fan_ctrl is
  port (clk : in std_ulogic; level : in natural range 0 to 100; fan : out std_ulogic);
end entity fan_ctrl;

architecture rtl of fan_ctrl is
begin
  drive : entity work.pwm_gen
    generic map (PERIOD => "250")
    port map (clk => clk, duty => level, pwm => fan);
end architecture rtl;
