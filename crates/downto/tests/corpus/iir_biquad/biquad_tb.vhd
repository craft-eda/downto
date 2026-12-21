-- Drives a chirp, noise and a step through a three-section cascade and
-- compares every output with an integer model; also exercises the bypass
-- and hold modes.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
library audio_lib;
use audio_lib.biquad_pkg.all;
use std.env.finish;

entity biquad_tb is
  generic (
    SAMPLE_RATE : natural := 48000;   -- Hz
    CORNER      : natural := 3000;    -- Hz
    SAMPLES     : positive := 400
  );
end entity biquad_tb;

architecture sim of biquad_tb is
  constant FS : frequency := SAMPLE_RATE * 1 Hz;
  constant F0 : frequency := CORNER * 1 Hz;
  constant BANK : coef_array := (
    0 => design(lowpass, F0, FS, 0.707),
    1 => design(notch, 2 * F0, FS, 2.0),
    2 => design(highpass, F0 / 10, FS, 0.6));
  constant N : positive := BANK'length;
  constant PERIOD : time := 1 sec / 100_000_000;

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal mode      : run_mode := filtering;
  signal in_valid  : std_ulogic := '0';
  signal in_data   : signed(DATA_BITS - 1 downto 0) := (others => '0');
  signal out_valid : std_ulogic;
  signal out_data  : signed(DATA_BITS - 1 downto 0);
  signal stop_clk  : boolean := false;
  signal drained   : boolean := false;
  signal last_output : signed(DATA_BITS - 1 downto 0);

  type model_state is array (0 to N - 1) of integer_vector(0 to 3);

  function sample(n : natural) return integer is
    variable phase : real;
  begin
    if n < SAMPLES / 2 then
      phase := MATH_PI * real(n) * real(n) / real(SAMPLES);
      return integer(1500.0 * sin(phase));
    elsif n < 3 * SAMPLES / 4 then
      return ((n * 1103 + 12345) mod 4001) - 2000;
    else
      return 2047;
    end if;
  end function sample;
begin
  clk <= not clk after PERIOD / 2 when not stop_clk;

  dut : entity audio_lib.biquad_cascade
    generic map (SECTIONS => BANK)
    port map (clk => clk, rst => rst, mode => mode, in_valid => in_valid,
              in_data => in_data, out_valid => out_valid, out_data => out_data);

  stimulus : process is
  begin
    for i in BANK'range loop
      report "section " & integer'image(i) & " " & to_string(BANK(i));
    end loop;
    assert frequency'image(F0) = integer'image(CORNER) & " hz"
      report "image of frequency: " & frequency'image(F0) severity failure;
    assert run_mode'succ(bypass) = filtering and run_mode'pred(hold) = filtering
      and run_mode'pos(hold) = 2 and filter_kind'val(3) = notch
      report "enumeration attributes" severity failure;

    wait until falling_edge(clk);
    rst <= '0';
    for k in 0 to SAMPLES - 1 loop
      wait until falling_edge(clk);
      in_data  <= to_signed(sample(k), DATA_BITS);
      in_valid <= '1';
    end loop;
    wait until falling_edge(clk);
    in_valid <= '0';
    wait until drained;

    -- Mode checks: bypass copies the input, hold repeats the last output.
    wait until falling_edge(clk);
    mode     <= bypass;
    in_data  <= to_signed(-777, DATA_BITS);
    in_valid <= '1';
    for i in 1 to N + 1 loop
      wait until rising_edge(clk);
    end loop;
    assert to_integer(out_data) = -777 report "bypass mode" severity failure;
    wait until falling_edge(clk);
    mode <= hold;
    for i in 1 to N + 1 loop
      wait until rising_edge(clk);
    end loop;
    assert out_data = last_output report "hold mode" severity failure;
    report "iir_biquad: PASS";
    stop_clk <= true;
    wait for PERIOD;
    finish;
  end process stimulus;

  collect : process is
    variable st     : model_state := (others => (others => 0));
    variable v, y   : integer;
    variable n      : natural := 0;
    variable energy : real := 0.0;
  begin
    outputs : loop
      wait until rising_edge(clk);
      next outputs when out_valid /= '1';
      v := sample(n);
      for s in st'range loop
        df1_step(BANK(s), v, st(s)(0), st(s)(1), st(s)(2), st(s)(3), y);
        v := y;
      end loop;
      assert to_integer(out_data) = v
        report "sample " & integer'image(n) & ": got " & integer'image(to_integer(out_data))
               & " expected " & integer'image(v)
        severity failure;
      energy := energy + real(v) ** 2;
      n := n + 1;
      exit outputs when n = SAMPLES;
    end loop outputs;
    report "output rms " & real'image(sqrt(energy / real(SAMPLES)));
    last_output <= to_signed(v, DATA_BITS);
    drained     <= true;
    wait;
  end process collect;
end architecture sim;
