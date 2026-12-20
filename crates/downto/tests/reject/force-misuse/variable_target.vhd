library ieee;
use ieee.std_logic_1164.all;

entity reset_sync_tb is
end entity reset_sync_tb;

architecture sim of reset_sync_tb is
  signal clk     : std_ulogic := '0';
  signal arst_n  : std_ulogic := '0';
  signal rst_out : std_ulogic;
begin
  clk <= not clk after 5 ns;

  stimulus : process is
    variable glitch : std_ulogic := '0';
  begin
    wait for 20 ns;
    arst_n <= '1';
    wait for 50 ns;
    glitch <= force '1';
    wait for 15 ns;
    arst_n <= release;
    wait for 30 ns;
    wait;
  end process stimulus;
end architecture sim;
