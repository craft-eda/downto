library ieee;
use ieee.std_logic_1164.all;

entity watchdog_tb is
end entity watchdog_tb;

architecture sim of watchdog_tb is
  signal kick    : std_ulogic := '0';
  signal timeout : std_ulogic := '0';
begin
  kicker : process is
    variable kicks : natural := 0;
  begin
    for i in 1 to 4 loop
      kick <= '1';
      wait for 10 ns;
      kick <= '0';
      wait for 90 ns;
      kicks := kicks + 1;
    end loop;
    timeout <= force '1';
    wait for 100 ns;
    kicks <= release;
    report integer'image(kicks) & " kicks";
    wait;
  end process kicker;
end architecture sim;
