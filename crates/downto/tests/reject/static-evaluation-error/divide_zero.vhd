library ieee;
use ieee.std_logic_1164.all;

package clock_plan is
  constant SYS_CLK_HZ  : positive := 100_000_000;
  constant PRESCALE    : natural  := 0;
  constant TICK_CYCLES : positive := SYS_CLK_HZ / PRESCALE;
end package clock_plan;

library ieee;
use ieee.std_logic_1164.all;
use work.clock_plan.all;

entity tick_gen is
  port (clk : in std_ulogic; tick : out std_ulogic);
end entity tick_gen;

architecture rtl of tick_gen is
  signal count : natural range 0 to TICK_CYCLES - 1 := 0;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      count <= 0 when count = TICK_CYCLES - 1 else count + 1;
      tick  <= '1' when count = 0 else '0';
    end if;
  end process step;
end architecture rtl;
