library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;

entity pwm_ratio is
  generic (
    DUTY  : real := 0.3;
    WIDTH : positive := 8
  );
  port (
    clk : in  std_ulogic;
    pwm : out std_ulogic
  );
end entity pwm_ratio;

architecture rtl of pwm_ratio is
  constant LEVEL     : real := round(DUTY * 2.0 ** WIDTH);
  constant THRESHOLD : unsigned(WIDTH - 1 downto 0) := to_unsigned(LEVEL, WIDTH);
  signal phase       : unsigned(WIDTH - 1 downto 0) := (others => '0');
begin
  ramp : process (clk) is
  begin
    if rising_edge(clk) then
      phase <= phase + 1;
      pwm   <= '1' when phase < THRESHOLD else '0';
    end if;
  end process ramp;
end architecture rtl;
