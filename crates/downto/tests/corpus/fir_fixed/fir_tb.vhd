library ieee;
use ieee.std_logic_1164.all;
use ieee.fixed_pkg.all;
use std.env.finish;

library dsp_lib;
use dsp_lib.fir_pkg.all;

entity fir_tb is
  generic (TAPS : positive := 11; CUTOFF : real := 0.125);
end entity fir_tb;

architecture sim of fir_tb is
  constant EXPECTED : coef_array(0 to TAPS - 1) := lowpass(TAPS, CUTOFF);

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal valid_in  : std_ulogic := '0';
  signal valid_out : std_ulogic;
  signal din       : sfixed(0 downto -11) := (others => '0');
  signal dout      : sfixed(0 downto -11);
begin
  clk <= not clk after 5 ns;

  dut : entity dsp_lib.fir
    generic map (TAPS => TAPS, CUTOFF => CUTOFF, DATA_INT => din'high, DATA_FRAC => -din'low)
    port map (
      clk => clk, rst => rst, valid_in => valid_in, din => din,
      valid_out => valid_out, dout => dout
    );

  stimulus : process is
    constant HALF : sfixed(0 downto -11) := to_sfixed(0.5, 0, -11);
  begin
    wait for 22 ns;
    rst <= '0';
    for sample in 0 to TAPS + 2 loop
      wait until falling_edge(clk);
      valid_in <= '1';
      din <= HALF when sample = 0 else (others => '0');
    end loop;
    wait until falling_edge(clk);
    valid_in <= '0';
    wait for 50 ns;
    finish;
  end process stimulus;

  -- The impulse response must reproduce half of each quantised coefficient.
  check : process is
    variable index : natural := 0;
  begin
    wait until rising_edge(clk) and valid_out = '1';
    while index < TAPS loop
      assert abs (to_real(dout) - to_real(EXPECTED(index)) / 2.0) < 2.0 ** (-10)
        report "tap " & integer'image(index) & " mismatch" severity error;
      index := index + 1;
      wait until rising_edge(clk);
    end loop;
    wait;
  end process check;
end architecture sim;
