-- Windowed-sinc low-pass design as a generic package: each instance fixes the
-- number of taps, the normalised cutoff and the coefficient precision, and
-- exposes the quantised coefficients as a constant.
library ieee;
use ieee.math_real.all;

package fir_design_g is
  generic (
    TAPS       : positive;
    CUTOFF     : real;       -- fraction of the input sample rate, 0 < CUTOFF < 0.5
    COEF_BITS  : positive := 14
  );
  function design return integer_vector;
  constant COEFFS : integer_vector(0 to TAPS - 1);
  function coefficient_sum return integer;
end package fir_design_g;

package body fir_design_g is
  function design return integer_vector is
    variable h     : real_vector(0 to TAPS - 1);
    variable q     : integer_vector(0 to TAPS - 1);
    variable mid   : real := real(TAPS - 1) / 2.0;
    variable t     : real;
    variable total : real := 0.0;
  begin
    for i in h'range loop
      t := real(i) - mid;
      if abs t < 1.0e-9 then
        h(i) := 2.0 * CUTOFF;
      else
        h(i) := sin(MATH_2_PI * CUTOFF * t) / (MATH_PI * t);
      end if;
      -- Hamming window.
      h(i)  := h(i) * (0.54 - 0.46 * cos(MATH_2_PI * real(i) / real(TAPS - 1)));
      total := total + h(i);
    end loop;
    for i in h'range loop
      q(i) := integer(round(h(i) / total * 2.0 ** (COEF_BITS - 1)));
    end loop;
    return q;
  end function design;

  constant COEFFS : integer_vector(0 to TAPS - 1) := design;

  function coefficient_sum return integer is
    variable s : integer := 0;
  begin
    for i in COEFFS'range loop
      s := s + COEFFS(i);
    end loop;
    return s;
  end function coefficient_sum;
end package body fir_design_g;
