library ieee;
use ieee.std_logic_1164.all;
use ieee.math_real.all;
use std.env.finish;
library sat_lib;
use sat_lib.audio16;

entity audio_chain_tb is
  generic (SAMPLES : positive := 64);
end entity audio_chain_tb;

architecture sim of audio_chain_tb is
  alias s16 is audio16.sample_t;
  alias HALF_EVEN is audio16.HALF_EVEN [return audio16.round_mode_t];

  function smoothing(n : positive) return real_vector is
    variable r : real_vector(0 to n - 1);
  begin
    for i in r'range loop
      r(i) := 1.0 / real(n);
    end loop;
    return r;
  end function;

  signal clk   : std_ulogic := '0';
  signal rst   : std_ulogic := '1';
  signal valid : std_ulogic := '0';
  signal x16   : s16 := 0;
  signal y16   : s16;
  signal x12   : sat_lib.audio12.sample_t := 0;
  signal y12   : sat_lib.audio12.sample_t;
  signal done  : boolean := false;
begin
  clk <= not clk after 5 ns when not done;

  hifi : entity work.fir_stage
    generic map (arith => sat_lib.audio16, COEFFS => smoothing(4))
    port map (clk, rst, valid, x16, y16);

  lofi : entity work.fir_stage
    generic map (arith => sat_lib.audio12)
    port map (clk => clk, rst => rst, in_valid => valid, in_data => x12, out_data => y12);

  stimulus : process is
    variable delayed : sat_lib.sample_delay8.line_t := sat_lib.sample_delay8.EMPTY;
    variable phase   : real := 0.0;
  begin
    assert audio16.mul(audio16.ONE / 2, 3, HALF_EVEN) = 2
      report "half-even rounding" severity failure;
    wait until rising_edge(clk);
    rst <= '0';
    valid <= '1';
    for n in 1 to SAMPLES loop
      phase := phase + MATH_2_PI / 16.0;
      x16 <= audio16.from_real(0.9 * sin(phase));
      x12 <= sat_lib.audio12.from_real(0.9 * sin(phase));
      delayed := sat_lib.sample_delay8.push(delayed, n);
      wait until rising_edge(clk);
    end loop;
    assert sat_lib.sample_delay8.oldest(delayed) = SAMPLES - 7
      report "delay line depth" severity failure;
    assert abs y16 < audio16.MAX_CODE report "smoothed output saturated" severity error;
    done <= true;
    finish;
  end process stimulus;
end architecture sim;
