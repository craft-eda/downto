library ieee;
use ieee.std_logic_1164.all;
use ieee.math_real.all;
use ieee.float_pkg.all;
use std.env.finish;
use work.beam_pkg.all;

entity beamformer_tb is
  generic (
    CHANNELS : positive := 8;
    BEAMS    : positive := 5;
    TARGET   : natural := 4
  );
end entity beamformer_tb;

architecture sim of beamformer_tb is
  constant SPAN_DEG    : natural := 60;
  constant SAMPLE_BITS : positive := 12;
  constant ANGLES      : angle_list := beam_angles(BEAMS, real(SPAN_DEG) * MATH_PI / 180.0);
  constant AMPLITUDE   : real := 0.8 * 2.0 ** (SAMPLE_BITS - 1);
  constant TONE        : real := 0.0625;  -- cycles per sample
  constant RUNS        : positive := 64;

  signal clk        : std_ulogic := '0';
  signal vref       : std_ulogic := 'H';
  signal valid      : std_ulogic := '0';
  signal samples    : sample_array(0 to CHANNELS - 1) := (others => (0, 0));
  signal mode       : std_ulogic_vector(1 downto 0) := "00";
  signal power      : power_array(0 to BEAMS - 1);
  signal best       : natural range 0 to BEAMS - 1;
  signal best_valid : std_ulogic;
  signal stop       : boolean := false;
begin
  assert TARGET < BEAMS severity failure;

  clk <= not clk after 4 ns when not stop;

  dut : entity work.beamformer
    generic map (CHANNELS => CHANNELS, BEAMS => BEAMS, SAMPLE_BITS => SAMPLE_BITS, SPAN_DEG => SPAN_DEG)
    port map (
      clk => clk, vref => vref, valid => valid, samples => samples, mode => mode,
      fixed_beam => BEAMS - 1, power => power, best => best, best_valid => best_valid
    );

  stimulus : process is
    variable phase : real;
    variable hits  : natural := 0;
  begin
    for n in 0 to RUNS - 1 loop
      for c in samples'range loop
        phase := MATH_2_PI * (TONE * real(n) - 0.5 * real(c) * sin(ANGLES(TARGET)));
        samples(c) <= (re => integer(round(AMPLITUDE * cos(phase))), im => integer(round(AMPLITUDE * sin(phase))));
      end loop;
      valid <= '1';
      wait until rising_edge(clk);
      valid <= '0';
      wait until rising_edge(clk);
      assert best_valid = '1' severity failure;
      if best = TARGET then
        hits := hits + 1;
      end if;
    end loop;
    report "beam " & integer'image(TARGET) & " won " & integer'image(hits) & " of " & integer'image(RUNS);
    assert hits = RUNS severity failure;

    -- Fixed-beam mode overrides the search; mode "1-" holds the last choice.
    mode  <= "01";
    valid <= '1';
    wait until rising_edge(clk);
    wait until rising_edge(clk);
    assert best = BEAMS - 1 severity failure;
    mode <= "10";
    wait until rising_edge(clk);
    wait until rising_edge(clk);
    assert best = BEAMS - 1 and best_valid = '0' severity failure;
    assert power(TARGET) >= to_float(0, power(TARGET)) severity failure;
    stop <= true;
    finish;
  end process stimulus;
end architecture sim;
