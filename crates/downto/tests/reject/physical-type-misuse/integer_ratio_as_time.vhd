library ieee;
use ieee.std_logic_1164.all;

entity baud_timer is
  generic (
    PERIOD : time := 8680 ns;
    BITS   : positive := 10
  );
  port (
    start : in  std_ulogic;
    tick  : out std_ulogic
  );
end entity baud_timer;

architecture behav of baud_timer is
  constant HALF : time := PERIOD / 2 ns;
begin
  run : process is
  begin
    tick <= '0';
    wait until start = '1';
    wait for HALF;
    for i in 1 to BITS loop
      tick <= '1', '0' after HALF;
      wait for PERIOD;
    end loop;
  end process run;
end architecture behav;
