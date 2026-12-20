library ieee;
use ieee.std_logic_1164.all;

entity settle_model is
  port (target : in real; done : out std_ulogic);
end entity settle_model;

architecture model of settle_model is
begin
  settle : process is
    variable error_v : real;
    variable steps   : natural := 0;
  begin
    error_v := target;
    while error_v loop
      error_v := error_v * 0.5;
      steps := steps + 1;
    end loop;
    done <= '1';
    report "settled after " & integer'image(steps) & " steps";
    wait on target;
  end process settle;
end architecture model;
