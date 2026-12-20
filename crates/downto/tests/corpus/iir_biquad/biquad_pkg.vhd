-- Biquad coefficient design (audio cookbook formulas) quantised to Q2.13,
-- with a physical type for frequencies.
library ieee;
use ieee.math_real.all;

package biquad_pkg is
  type frequency is range 0 to integer'high
    units
      Hz;
      kHz = 1000 Hz;
      MHz = 1000 kHz;
    end units;

  constant FRAC_BITS : natural := 13;
  constant DATA_BITS : positive := 12;

  type filter_kind is (lowpass, highpass, bandpass, notch, allpass);

  type coef_t is record
    b0, b1, b2 : integer;
    a1, a2     : integer;
  end record coef_t;

  type coef_array is array (natural range <>) of coef_t;

  constant PASS_THROUGH : coef_t := (b0 => 2 ** FRAC_BITS, others => 0);

  function design(kind : filter_kind; f0, fs : frequency; q : real) return coef_t;
  function to_string(c : coef_t) return string;
  function in_hz(f : frequency) return real;

  type run_mode is (bypass, filtering, hold);

  -- Saturating clamp to DATA_BITS.
  function clip(x : integer) return integer;
  function q_shift(x : integer) return integer;
  -- One Direct Form I step on integer state.
  procedure df1_step(constant c : in coef_t; constant x : in integer;
                     variable x1, x2, y1, y2 : inout integer; variable y : out integer);
end package biquad_pkg;

package body biquad_pkg is
  function in_hz(f : frequency) return real is
  begin
    return real(f / 1 Hz);
  end function in_hz;

  function design(kind : filter_kind; f0, fs : frequency; q : real) return coef_t is
    constant W0    : real := MATH_2_PI * in_hz(f0) / in_hz(fs);
    constant ALPHA : real := sin(W0) / (2.0 * q);
    constant COSW  : real := cos(W0);
    variable b     : real_vector(0 to 2);
    variable a     : real_vector(0 to 2);
    constant SCALE : real := 2.0 ** FRAC_BITS;
  begin
    a := (1.0 + ALPHA, -2.0 * COSW, 1.0 - ALPHA);
    case kind is
      when lowpass  => b := ((1.0 - COSW) / 2.0, 1.0 - COSW, (1.0 - COSW) / 2.0);
      when highpass => b := ((1.0 + COSW) / 2.0, -(1.0 + COSW), (1.0 + COSW) / 2.0);
      when bandpass => b := (ALPHA, 0.0, -ALPHA);
      when notch    => b := (1.0, -2.0 * COSW, 1.0);
      when allpass  => b := (1.0 - ALPHA, -2.0 * COSW, 1.0 + ALPHA);
    end case;
    return (b0 => integer(round(b(0) / a(0) * SCALE)),
            b1 => integer(round(b(1) / a(0) * SCALE)),
            b2 => integer(round(b(2) / a(0) * SCALE)),
            a1 => integer(round(a(1) / a(0) * SCALE)),
            a2 => integer(round(a(2) / a(0) * SCALE)));
  end function design;

  function to_string(c : coef_t) return string is
  begin
    return "(" & integer'image(c.b0) & "," & integer'image(c.b1) & "," & integer'image(c.b2)
           & " /" & integer'image(c.a1) & "," & integer'image(c.a2) & ")";
  end function to_string;

  function clip(x : integer) return integer is
    constant HI : integer := 2 ** (DATA_BITS - 1) - 1;
  begin
    if x > HI then
      return HI;
    elsif x < -HI - 1 then
      return -HI - 1;
    end if;
    return x;
  end function clip;

  function q_shift(x : integer) return integer is
    variable r : integer := x + 2 ** (FRAC_BITS - 1);
  begin
    -- Floor division keeps the rounding symmetric to the hardware shift.
    if r < 0 then
      r := r - (2 ** FRAC_BITS - 1);
    end if;
    return r / 2 ** FRAC_BITS;
  end function q_shift;

  procedure df1_step(constant c : in coef_t; constant x : in integer;
                     variable x1, x2, y1, y2 : inout integer; variable y : out integer) is
    variable acc : integer;
    variable out_v : integer;
  begin
    acc   := c.b0 * x + c.b1 * x1 + c.b2 * x2 - c.a1 * y1 - c.a2 * y2;
    out_v := clip(q_shift(acc));
    x2 := x1;
    x1 := x;
    y2 := y1;
    y1 := out_v;
    y  := out_v;
  end procedure df1_step;
end package body biquad_pkg;
