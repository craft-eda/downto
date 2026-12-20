library ieee;
use ieee.std_logic_1164.all;
use ieee.math_real.all;
use ieee.fixed_pkg.all;

package fir_pkg is
  constant COEF_INT  : natural := 1;
  constant COEF_FRAC : natural := 15;

  subtype coef_t is sfixed(COEF_INT downto -COEF_FRAC);
  type coef_array is array (natural range <>) of coef_t;
  type real_array is array (natural range <>) of real;

  function sinc(x : real) return real;
  function hamming(n : natural; taps : positive) return real;
  function lowpass(taps : positive; cutoff : real) return coef_array;
  function gain(c : coef_array) return real;
  function guard_bits(taps : positive) return natural;
end package fir_pkg;

package body fir_pkg is
  function sinc(x : real) return real is
  begin
    if abs x < 1.0e-9 then
      return 1.0;
    end if;
    return sin(MATH_PI * x) / (MATH_PI * x);
  end function sinc;

  function hamming(n : natural; taps : positive) return real is
  begin
    if taps = 1 then
      return 1.0;
    end if;
    return 0.54 - 0.46 * cos(MATH_2_PI * real(n) / real(taps - 1));
  end function hamming;

  function lowpass(taps : positive; cutoff : real) return coef_array is
    constant MID  : real := real(taps - 1) / 2.0;
    variable raw  : real_array(0 to taps - 1);
    variable sum  : real := 0.0;
    variable taps_out : coef_array(0 to taps - 1);
  begin
    assert cutoff > 0.0 and cutoff < 0.5
      report "cutoff must be a fraction of the sample rate below Nyquist" severity failure;
    for n in raw'range loop
      raw(n) := 2.0 * cutoff * sinc(2.0 * cutoff * (real(n) - MID)) * hamming(n, taps);
      sum := sum + raw(n);
    end loop;
    for n in raw'range loop
      taps_out(n) := to_sfixed(raw(n) / sum, COEF_INT, -COEF_FRAC);
    end loop;
    return taps_out;
  end function lowpass;

  function gain(c : coef_array) return real is
    variable s : real := 0.0;
  begin
    for i in c'range loop
      s := s + to_real(c(i));
    end loop;
    return s;
  end function gain;

  function guard_bits(taps : positive) return natural is
  begin
    return integer(ceil(log2(real(taps))));
  end function guard_bits;
end package body fir_pkg;
