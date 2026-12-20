library ieee;
use ieee.std_logic_1164.all;

package strobe_pkg is
  procedure pulse(signal line_out : out std_ulogic; constant width : in positive);
  procedure idle(signal line_out : out std_ulogic);
end package strobe_pkg;

package body strobe_pkg is
  procedure pulse(signal line_out : inout std_ulogic; constant width : in positive) is
  begin
    line_out <= '1';
    for i in 1 to width loop
      wait for 10 ns;
    end loop;
    line_out <= '0';
  end procedure;

  procedure idle(signal line_out : out std_ulogic) is
  begin
    line_out <= '0';
  end procedure;
end package body strobe_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.strobe_pkg.all;

entity strobe_tb is
end entity strobe_tb;

architecture sim of strobe_tb is
  signal strobe : std_ulogic := '0';
begin
  drive : process is
  begin
    idle(strobe);
    wait for 20 ns;
    pulse(strobe, 3);
    wait;
  end process drive;
end architecture sim;
