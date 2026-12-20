library ieee;
use ieee.std_logic_1164.all;

entity reset_gen is
  generic (
    CYCLES : positive := 16;
    PERIOD : time := 20 ns
  );
  port (
    rst : out std_ulogic;
    clk : out std_ulogic
  );
end entity reset_gen;

architecture behav of reset_gen is
  signal level : std_ulogic := '0';
begin
  level <= not level after PERIOD / 2;
  clk   <= level;

  deassert : process is
  begin
    rst <= '1';
    wait for CYCLES * PERIOD + 5;
    rst <= '0';
    wait;
  end process deassert;
end architecture behav;
