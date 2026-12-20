library ieee;
use ieee.std_logic_1164.all;

entity tick_timer is
  generic (PERIOD : positive := 100);
  port (
    clk  : in  std_ulogic;
    rst  : in  std_ulogic;
    tick : out std_ulogic
  );
end entity tick_timer;

architecture rtl of tick_timer is
  type count_t is range 0 to PERIOD - 1;
  signal count : count_t := 0;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      tick <= '0';
      if rst = '1' or count = count_t'high then
        count <= 0;
        tick  <= not rst;
      else
        count <= count + 1;
      end if;
    end if;
  end process step;
end architecture rtl;
