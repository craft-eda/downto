library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity pwm_out is
  generic (
    BITS   : positive := 8;
    INVERT : boolean  := false
  );
  port (
    clk  : in  std_ulogic;
    duty : in  unsigned(BITS - 1 downto 0);
    pwm  : out std_ulogic
  );
end entity pwm_out;

architecture rtl of pwm_out is
  signal phase : unsigned(BITS - 1 downto 0) := (others => '0');
  signal level : std_ulogic := '0';
begin
  count : process (clk) is
  begin
    if rising_edge(clk) then
      phase <= phase + 1;
      level <= '1' when phase < duty else '0';
    end if;
  end process count;
  pwm <= not level when INVERT else level;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity led_dimmer is
  port (
    clk        : in  std_ulogic;
    brightness : in  unsigned(7 downto 0);
    led_n      : out std_ulogic
  );
end entity led_dimmer;

architecture rtl of led_dimmer is
  component pwm_out is
    generic (
      BITS   : positive   := 8;
      INVERT : std_ulogic := '1'
    );
    port (
      clk  : in  std_ulogic;
      duty : in  unsigned(BITS - 1 downto 0);
      pwm  : out std_ulogic
    );
  end component pwm_out;
begin
  dim : component pwm_out
    generic map (BITS => 8)
    port map (clk => clk, duty => brightness, pwm => led_n);
end architecture rtl;
