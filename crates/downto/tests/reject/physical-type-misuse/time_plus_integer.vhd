library ieee;
use ieee.std_logic_1164.all;

entity pulse_stretch is
  generic (HOLD : time := 50 ns);
  port (
    trig : in  std_ulogic;
    q    : out std_ulogic
  );
end entity pulse_stretch;

architecture behav of pulse_stretch is
begin
  stretch : process is
    variable deadline : time := 0 ns;
  begin
    wait until trig = '1';
    deadline := now + 50;
    q <= '1';
    wait for deadline - now;
    q <= '0';
  end process stretch;
end architecture behav;
