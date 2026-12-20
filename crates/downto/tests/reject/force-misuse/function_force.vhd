library ieee;
use ieee.std_logic_1164.all;

entity fault_inject_tb is
end entity fault_inject_tb;

architecture sim of fault_inject_tb is
  signal sense : std_ulogic := '0';
  signal alarm : std_ulogic;

  function stuck(level : std_ulogic) return std_ulogic is
  begin
    sense <= force level;
    return level;
  end function;
begin
  alarm <= sense;

  inject : process is
    variable seen : std_ulogic;
  begin
    seen := stuck('1');
    wait for 10 ns;
    report "alarm " & std_ulogic'image(alarm) & " seen " & std_ulogic'image(seen);
    wait;
  end process inject;
end architecture sim;
