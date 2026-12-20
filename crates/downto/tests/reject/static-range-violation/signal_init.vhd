library ieee;
use ieee.std_logic_1164.all;

entity pwm_gen is
  port (
    clk   : in  std_ulogic;
    duty  : in  natural range 0 to 15;
    pwm   : out std_ulogic
  );
end entity pwm_gen;

architecture rtl of pwm_gen is
  signal phase : natural range 0 to 15 := 16;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      if phase = 15 then
        phase <= 0;
      else
        phase <= phase + 1;
      end if;
      if phase < duty then
        pwm <= '1';
      else
        pwm <= '0';
      end if;
    end if;
  end process step;
end architecture rtl;
