library ieee;
use ieee.std_logic_1164.all;

entity burst_monitor is
  generic (LIMIT : positive := 16);
  port (
    clk   : in std_ulogic;
    valid : in std_ulogic;
    last  : in std_ulogic
  );
end entity burst_monitor;

architecture sim of burst_monitor is
begin
  watch : process (clk) is
    variable beats : natural := 0;
  begin
    if rising_edge(clk) and valid = '1' then
      beats := beats + 1;
      if last = '1' then
        assert beats <= LIMIT
          report "burst of " & beats & " beats exceeds the limit"
          severity error;
        beats := 0;
      end if;
    end if;
  end process watch;
end architecture sim;
