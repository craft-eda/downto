library ieee;
use ieee.std_logic_1164.all;

entity rtc_counter is
  generic (MAX_SECONDS : positive := 86_400);
  port (
    clk    : in  std_ulogic;
    pps    : in  std_ulogic;
    rollover : out std_ulogic
  );
end entity rtc_counter;

architecture rtl of rtc_counter is
  type duration is range 0 to MAX_SECONDS * 1000
    units
      msec;
      sec = 1000 msec;
    end units;
  signal elapsed : duration := 0 msec;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) and pps = '1' then
      elapsed <= 0 msec when elapsed = duration'high - 999 msec else elapsed + 1 sec;
    end if;
  end process step;
  rollover <= '1' when elapsed = 0 msec else '0';
end architecture rtl;
