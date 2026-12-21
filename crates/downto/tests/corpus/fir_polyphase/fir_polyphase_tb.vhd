-- Compares the polyphase decimator with a direct-form decimated FIR on a
-- two-tone input, an impulse train and full-scale steps that saturate.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
library dsp_lib;
use dsp_lib.fir_arith_pkg.all;

package lowpass_32 is new dsp_lib.fir_design_g
  generic map (TAPS => 32, CUTOFF => 0.11, COEF_BITS => 14);

library dsp_lib;
package lowpass_21 is new dsp_lib.fir_design_g
  generic map (TAPS => 21, CUTOFF => 0.2);

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
library dsp_lib;
use dsp_lib.fir_arith_pkg.all;
use std.env.finish;

entity fir_polyphase_tb is
  generic (
    DECIM  : positive := 4;
    LONG   : boolean := true;
    BLOCKS : positive := 40
  );
end entity fir_polyphase_tb;

architecture sim of fir_polyphase_tb is
  function pick_coefficients return integer_vector is
  begin
    if LONG then
      return work.lowpass_32.COEFFS;
    else
      return work.lowpass_21.COEFFS;
    end if;
  end function pick_coefficients;

  constant H        : integer_vector := pick_coefficients;
  constant SHIFT    : natural := 13;
  constant IN_WIDTH : positive := 12;
  constant SAMPLES  : positive := BLOCKS * DECIM;
  constant PERIOD   : time := 8 ns;

  type segment is (two_tone, impulses, steps, quiet);

  function segment_of(n : natural) return segment is
  begin
    return segment'val((n * 4 / SAMPLES) mod 4);
  end function segment_of;

  function stimulus return integer_vector is
    variable x : integer_vector(0 to SAMPLES - 1);
  begin
    for n in x'range loop
      case segment_of(n) is
        when two_tone =>
          x(n) := integer(round(900.0 * sin(0.05 * MATH_2_PI * real(n))
                                + 700.0 * sin(0.37 * MATH_2_PI * real(n))));
        when impulses =>
          x(n) := 2047 when n mod 7 = 0 else 0;
        when steps =>
          x(n) := 2047 when (n / 9) mod 2 = 0 else -2048;
        when quiet =>
          null;
          x(n) := 0;
      end case;
    end loop;
    return x;
  end function stimulus;

  constant X : integer_vector(0 to SAMPLES - 1) := stimulus;

  function reference(m : natural) return integer is
    variable acc : integer := 0;
    constant n   : natural := m * DECIM;
  begin
    for i in H'range loop
      exit when i > n;
      acc := acc + H(i) * X(n - i);
    end loop;
    return clamp(round_shift(acc, SHIFT), IN_WIDTH);
  end function reference;

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal in_valid  : std_ulogic := '0';
  signal in_data   : signed(IN_WIDTH - 1 downto 0) := (others => '0');
  signal out_valid : std_ulogic;
  signal out_data  : signed(IN_WIDTH - 1 downto 0);
  signal finished  : boolean := false;
begin
  clk <= not clk after PERIOD / 2 when not finished;

  dut : entity dsp_lib.fir_polyphase
    generic map (DECIM => DECIM, COEFFS => H, IN_WIDTH => IN_WIDTH,
                 OUT_WIDTH => IN_WIDTH, SHIFT => SHIFT)
    port map (clk, rst, in_valid, in_data, out_valid, out_data);

  feed : process is
  begin
    wait for 2 * PERIOD;
    wait until falling_edge(clk);
    rst <= '0';
    for n in X'range loop
      wait until falling_edge(clk);
      in_data  <= to_signed(X(n), IN_WIDTH);
      in_valid <= '1';
    end loop;
    wait until falling_edge(clk);
    in_valid <= '0';
    wait;
  end process feed;

  verify : process is
    variable m         : natural := 0;
    variable want      : integer;
    variable saturated : natural := 0;
  begin
    report "taps " & integer'image(H'length) & ", sum "
           & integer'image(work.lowpass_32.coefficient_sum) & " / "
           & integer'image(work.lowpass_21.coefficient_sum);
    assert abs (work.lowpass_32.coefficient_sum - 2 ** 13) <= 16
      report "lowpass_32 DC gain is not unity" severity failure;
    assert sat12(5000) = 2047 and sat12(-5000) = -2048 and sat16(5000) = 5000
      report "generic saturate instances" severity failure;
    while m < BLOCKS loop
      wait until rising_edge(clk);
      if out_valid = '1' then
        want := reference(m);
        assert to_integer(out_data) = want
          report "output " & integer'image(m) & " (" & segment'image(segment_of(m * DECIM))
                 & "): got " & integer'image(to_integer(out_data)) & ", expected "
                 & integer'image(want)
          severity failure;
        if abs want = 2047 or want = -2048 then
          saturated := saturated + 1;
        end if;
        m := m + 1;
      end if;
    end loop;
    report integer'image(m) & " outputs, " & integer'image(saturated) & " saturated";
    report "fir_polyphase: PASS";
    finished <= true;
    wait for PERIOD;
    finish;
  end process verify;
end architecture sim;
