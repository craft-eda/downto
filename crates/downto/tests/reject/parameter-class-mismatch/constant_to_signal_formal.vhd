library ieee;
use ieee.std_logic_1164.all;

entity reset_ctl is
  port (
    clk   : in  std_ulogic;
    rst_n : out std_ulogic
  );
end entity reset_ctl;

architecture behav of reset_ctl is
  constant RESET_LEVEL : std_ulogic := '0';

  procedure hold_low(signal line : out std_ulogic; cycles : natural) is
  begin
    line <= '0';
    for i in 1 to cycles loop
      wait until rising_edge(clk);
    end loop;
    line <= '1';
  end procedure;
begin
  startup : process is
  begin
    hold_low(RESET_LEVEL, 4);
    wait;
  end process startup;
end architecture behav;
