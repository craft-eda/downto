library ieee;
use ieee.std_logic_1164.all;

entity energy_meter is
  generic (POWER_MW : natural := 250);
  port (
    busy   : in  std_ulogic;
    energy : out natural
  );
end entity energy_meter;

architecture behav of energy_meter is
begin
  integrate : process is
    variable started : time := 0 ns;
    variable active  : time;
  begin
    energy <= 0;
    loop
      wait until busy = '1';
      started := now;
      wait until busy = '0';
      active := now - started;
      energy <= energy + (active mod 1000) / 1 ns;
    end loop;
  end process integrate;
end architecture behav;
