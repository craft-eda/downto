library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.timing_pkg.all;

entity timing_tb is
  generic (STAGES : positive := 3; PVT : corner := SLOW);
end entity timing_tb;

architecture sim of timing_tb is
  constant PERIOD : time := 10 ns;
  signal clk : std_ulogic := '0';
  signal d   : std_ulogic_vector(7 downto 0) := (others => '0');
  signal q   : std_ulogic_vector(7 downto 0);
begin
  clk <= not clk after PERIOD / 2;

  dut : entity work.sync_pipe
    generic map (STAGES => STAGES, LOAD => 2 pF, DRIVE => 150.0, PVT => PVT)
    port map (clk => clk, d => d, q => q);

  stimulus : process is
    alias activity is << signal .timing_tb.dut.activity : natural >>;
    alias settled is << signal .timing_tb.dut.settled : boolean >>;
    constant LATENCY : time := STAGES * PERIOD + 2 * PERIOD;
  begin
    for value in 1 to 10 loop
      wait until falling_edge(clk);
      d <= std_ulogic_vector(to_unsigned(value * 23 mod 256, 8));
    end loop;
    wait for LATENCY;
    assert q = std_ulogic_vector(to_unsigned(230 mod 256, 8)) report "pipeline output" severity error;
    assert activity = 10 report "transactions: " & integer'image(activity) severity error;
    assert settled report "input never settled" severity error;
    finish;
  end process stimulus;
end architecture sim;
