library ieee;
use ieee.std_logic_1164.all;

entity watchdog is
  port (
    clk    : in  std_ulogic;
    kick   : in  std_ulogic;
    expire : out std_ulogic
  );
end entity watchdog;

architecture rtl of watchdog is
  constant CLK_PERIOD : time    := 10 ns;
  constant TIMEOUT    : time    := 2 sec;
  constant LIMIT      : integer := integer'high + TIMEOUT / CLK_PERIOD;
  signal count        : natural := 0;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      if kick = '1' then
        count <= 0;
      elsif count < LIMIT then
        count <= count + 1;
      end if;
    end if;
  end process step;
  expire <= '1' when count = LIMIT else '0';
end architecture rtl;
