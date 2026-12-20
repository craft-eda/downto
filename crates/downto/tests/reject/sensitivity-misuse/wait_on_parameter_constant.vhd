library ieee;
use ieee.std_logic_1164.all;

package clocking_pkg is
  procedure wait_cycles(signal clk : in std_ulogic; constant n : in natural);
  procedure wait_edge(signal clk : in std_ulogic; constant level : in std_ulogic);
end package clocking_pkg;

package body clocking_pkg is
  procedure wait_cycles(signal clk : in std_ulogic; constant n : in natural) is
  begin
    for i in 1 to n loop
      wait until rising_edge(clk);
    end loop;
  end procedure;

  procedure wait_edge(signal clk : in std_ulogic; constant level : in std_ulogic) is
  begin
    if clk = level then
      wait until clk /= level;
    end if;
    wait on level until clk = '1';
  end procedure;
end package body clocking_pkg;
