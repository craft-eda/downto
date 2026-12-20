library ieee;
use ieee.std_logic_1164.all;

entity sample_rate is
  generic (
    CLOCK_HZ  : positive := 48_000_000;
    OVERSAMPLE : natural := 0
  );
  port (clk : in std_ulogic; strobe : out std_ulogic);
end entity sample_rate;

architecture rtl of sample_rate is
  function cycles(clock : positive; ratio : natural) return positive is
  begin
    return clock / (48_000 * ratio);
  end function;
  constant PERIOD : positive := cycles(CLOCK_HZ, OVERSAMPLE);
  signal count    : natural range 0 to PERIOD - 1 := 0;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      count  <= 0 when count = PERIOD - 1 else count + 1;
      strobe <= '1' when count = 0 else '0';
    end if;
  end process step;
end architecture rtl;
