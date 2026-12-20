library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity pwm_gen is
  generic (BITS : positive := 8);
  port (
    clk  : in  std_ulogic;
    duty : in  std_ulogic_vector(BITS - 1 downto 0);
    pwm  : out std_ulogic
  );
end entity pwm_gen;

architecture rtl of pwm_gen is
  signal phase : natural range 0 to 2 ** BITS - 1 := 0;
begin
  ramp : process (clk) is
  begin
    if rising_edge(clk) then
      phase <= (phase + 1) mod 2 ** BITS;
    end if;
  end process ramp;

  compare : process (clk) is
    variable level : natural;
  begin
    if rising_edge(clk) then
      level := ieee.numeric_std.to_integer(ieee.numeric_std.unsigned(duty));
      if ieee.numeric_std.to_unsgined(phase, BITS) < ieee.numeric_std.unsigned(duty) then
        pwm <= '1';
      else
        pwm <= '0';
      end if;
    end if;
  end process compare;
end architecture rtl;
