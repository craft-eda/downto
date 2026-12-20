library ieee;
use ieee.std_logic_1164.all;

entity parity_inject_tb is
end entity parity_inject_tb;

architecture sim of parity_inject_tb is
  constant IDLE_PATTERN : std_ulogic_vector(7 downto 0) := x"A5";
  signal data   : std_ulogic_vector(7 downto 0) := IDLE_PATTERN;
  signal parity : std_ulogic;
begin
  parity <= xor data;

  inject : process is
  begin
    wait for 40 ns;
    IDLE_PATTERN <= force x"A4";
    wait for 20 ns;
    assert parity = '1' report "parity error not seen" severity error;
    data <= release;
    wait;
  end process inject;
end architecture sim;
