library ieee;
use ieee.std_logic_1164.all;
use std.env.all;
use work.lfsr_pkg.all;

entity lfsr_tb is
  generic (WIDTH : positive := 8);
end entity lfsr_tb;

architecture sim of lfsr_tb is
  constant PERIOD_NS : time := 10 ns;
  signal clk   : std_ulogic := '0';
  signal rst   : std_ulogic := '1';
  signal value : std_ulogic_vector(WIDTH - 1 downto 0);
  signal wrap  : std_ulogic;
begin
  clk <= not clk after PERIOD_NS / 2;

  dut : entity work.lfsr
    generic map (WIDTH => WIDTH, SEED => (WIDTH - 1 downto 0 => '1'))
    port map (clk => clk, rst => rst, enable => '1', value => value, wrap => wrap);

  check : process is
    variable steps : natural := 0;
  begin
    wait until rising_edge(clk);
    rst <= '0';
    wait until rising_edge(clk);
    loop
      wait until rising_edge(clk);
      steps := steps + 1;
      exit when wrap = '1';
      assert value /= (value'range => '0') report "lfsr locked up" severity failure;
    end loop;
    assert steps = period(WIDTH)
      report "period " & integer'image(steps) & " /= " & integer'image(period(WIDTH))
      severity error;
    finish;
  end process check;
end architecture sim;
