library ieee;
use ieee.std_logic_1164.all;

entity clock_gen is
  generic (CYCLES : positive := 100);
  port (
    clk  : out std_ulogic;
    done : out boolean
  );
end entity clock_gen;

architecture behav of clock_gen is
  constant PERIOD : time := 10;
  signal level    : std_ulogic := '0';
begin
  toggle : process is
  begin
    for i in 1 to 2 * CYCLES loop
      level <= not level;
      wait for PERIOD / 2;
    end loop;
    done <= true;
    wait;
  end process toggle;
  clk <= level;
end architecture behav;
