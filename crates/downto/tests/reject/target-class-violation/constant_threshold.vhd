library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity pwm_gen is
  generic (PERIOD : positive := 200);
  port (
    clk  : in  std_ulogic;
    duty : in  unsigned(7 downto 0);
    pwm  : out std_ulogic
  );
end entity pwm_gen;

architecture rtl of pwm_gen is
  constant DUTY_MAX : natural := 255;
  signal phase      : natural range 0 to PERIOD - 1 := 0;
begin
  tick : process (clk) is
    variable limit : natural;
  begin
    if rising_edge(clk) then
      limit := to_integer(duty) * PERIOD / 256;
      if limit > DUTY_MAX then
        DUTY_MAX := limit;
      end if;
      phase <= (phase + 1) mod PERIOD;
      pwm   <= '1' when phase < limit else '0';
    end if;
  end process tick;
end architecture rtl;
