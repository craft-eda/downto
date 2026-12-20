-- Fixed-point formats of the audio conditioning chain and helpers for
-- converting between them and reals.
library ieee;
use ieee.std_logic_1164.all;
use ieee.fixed_float_types.all;
use ieee.fixed_pkg.all;

package fixed_types_pkg is
  subtype sample_t is sfixed(0 downto -15);
  subtype coef_t   is sfixed(1 downto -14);
  subtype gain_t   is ufixed(3 downto -8);

  constant SAMPLE_LSB : real := 2.0 ** sample_t'low;
  constant SAMPLE_MAX : real := 1.0 - SAMPLE_LSB;

  function to_sample(r : real) return sample_t;
  function quantise(r : real) return real;
  function sample_image(s : sample_t) return string;

  -- Saturating, rounding resize into the sample format.
  function to_sample_sat(arg : sfixed) return sample_t;
end package fixed_types_pkg;

package body fixed_types_pkg is
  function to_sample(r : real) return sample_t is
  begin
    return to_sfixed(r, sample_t'high, sample_t'low, fixed_saturate, fixed_round);
  end function to_sample;

  function quantise(r : real) return real is
    variable q : real := r / SAMPLE_LSB;
  begin
    q := real(integer(q)) * SAMPLE_LSB;
    if q > SAMPLE_MAX then
      return SAMPLE_MAX;
    elsif q < -1.0 then
      return -1.0;
    end if;
    return q;
  end function quantise;

  function sample_image(s : sample_t) return string is
  begin
    return to_string(s) & " (" & real'image(to_real(s)) & ")";
  end function sample_image;

  function to_sample_sat(arg : sfixed) return sample_t is
  begin
    return resize(arg, sample_t'high, sample_t'low, fixed_saturate, fixed_round);
  end function to_sample_sat;
end package body fixed_types_pkg;
