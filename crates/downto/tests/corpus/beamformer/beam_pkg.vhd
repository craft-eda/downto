library ieee;
use ieee.math_real.all;
use ieee.math_complex.all;
use ieee.float_pkg.all;

package beam_pkg is
  constant COEF_BITS : positive := 12;
  constant COEF_ONE  : positive := 2 ** (COEF_BITS - 1) - 1;

  type cint is record
    re : integer;
    im : integer;
  end record;

  -- weights(beam, channel)
  type weight_matrix is array (natural range <>, natural range <>) of cint;
  type sample_array is array (natural range <>) of cint;  -- I/Q samples
  type angle_list is array (natural range <>) of real;
  type complex_array is array (natural range <>) of complex;
  type power_array is array (natural range <>) of float32;

  function quantize(z : complex) return cint;
  function steering(channels : positive; theta : real; spacing : real := 0.5) return complex_array;
  function beam_angles(beams : positive; span : real) return angle_list;
  function weights(beams, channels : positive; span : real) return weight_matrix;
  function magnitude2(z : cint) return natural;
end package beam_pkg;

package body beam_pkg is
  function quantize(z : complex) return cint is
  begin
    return (re => integer(round(z.re * real(COEF_ONE))), im => integer(round(z.im * real(COEF_ONE))));
  end function;

  -- Unit-gain phase ramp across a uniform linear array; spacing is in wavelengths.
  function steering(channels : positive; theta : real; spacing : real := 0.5) return complex_array is
    variable v : complex_array(0 to channels - 1);
  begin
    for c in v'range loop
      v(c) := exp(complex'(0.0, -MATH_2_PI * spacing * real(c) * sin(theta))) / real(channels);
    end loop;
    return v;
  end function;

  function beam_angles(beams : positive; span : real) return angle_list is
    variable a : angle_list(0 to beams - 1);
  begin
    for b in a'range loop
      if beams = 1 then
        a(b) := 0.0;
      else
        a(b) := -span / 2.0 + span * real(b) / real(beams - 1);
      end if;
    end loop;
    return a;
  end function;

  function weights(beams, channels : positive; span : real) return weight_matrix is
    constant angles : angle_list := beam_angles(beams, span);
    variable w      : weight_matrix(0 to beams - 1, 0 to channels - 1);
    variable s      : complex_array(0 to channels - 1);
  begin
    for b in angles'range loop
      s := steering(channels, angles(b));
      for c in s'range loop
        -- Matched filter: conjugate of the steering vector.
        w(b, c) := quantize(conj(s(c)));
      end loop;
    end loop;
    return w;
  end function;

  function magnitude2(z : cint) return natural is
  begin
    return z.re * z.re + z.im * z.im;
  end function;
end package body beam_pkg;
