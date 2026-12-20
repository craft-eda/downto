library ieee;
use ieee.std_logic_1164.all;

entity pll_lock_tb is
  generic (LOCK_TIME : time := 200 ns);
end entity pll_lock_tb;

architecture sim of pll_lock_tb is
  signal locked : std_ulogic := '0';
  signal enable : std_ulogic := '0';
begin
  locked <= '1' after LOCK_TIME;
  enable <= locked;

  override : process is
  begin
    wait for 50 ns;
    LOCK_TIME <= force 10 ns;
    wait for 10 ns;
    assert enable = '1' report "enable did not follow lock" severity error;
    locked <= release;
    wait;
  end process override;
end architecture sim;
