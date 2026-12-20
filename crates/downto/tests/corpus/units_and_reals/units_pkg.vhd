library ieee;
use ieee.math_real.all;

package units_pkg is
  type frequency is range 0 to integer'high
    units
      Hz;
      kHz = 1000 Hz;
      MHz = 1000 kHz;
      GHz = 1000 MHz;
    end units frequency;

  type distance is range 0 to 1E9
    units
      nm;
      um = 1_000 nm;
      mm = 1_000 um;
      cm = 10 mm;
      m  = 100 cm;
      mil = 25_400 nm;
      inch = 1000 mil;
    end units;

  type voltage is range -2 ** 30 to 2 ** 30 - 1
    units
      uV;
      mV = 1000 uV;
      V  = 1000 mV;
    end units voltage;

  type gain_db is range -120.0 to 60.0;
  type ratio is range 0.0 to 1.0;
  subtype probability is ratio range 0.0 to 1.0;

  constant SPEED_OF_LIGHT : real := 2.997_924_58E8;
  constant FR4_VELOCITY   : ratio := 0.47;

  function period_of(f : frequency) return time;
  function cycles(f : frequency; t : time) return natural;
  function divisor(clk_freq : frequency; rate : natural) return positive;
  function rate_error(clk_freq : frequency; rate : natural) return real;
  function propagation(trace : distance) return time;
  function to_linear(g : gain_db) return real;
  function scale(level : voltage; r : ratio) return voltage;
  function bits_for(n : natural) return positive;
end package units_pkg;

package body units_pkg is
  function period_of(f : frequency) return time is
  begin
    return 1 sec / (f / 1 Hz);
  end function period_of;

  function cycles(f : frequency; t : time) return natural is
  begin
    return integer(ceil(real(t / 1 ps) * real(f / 1 Hz) * 1.0E-12));
  end function cycles;

  function divisor(clk_freq : frequency; rate : natural) return positive is
  begin
    return (clk_freq / 1 Hz + rate / 2) / rate;
  end function divisor;

  function rate_error(clk_freq : frequency; rate : natural) return real is
    constant actual : real := real(clk_freq / 1 Hz) / real(divisor(clk_freq, rate));
  begin
    return abs (actual - real(rate)) / real(rate);
  end function rate_error;

  function propagation(trace : distance) return time is
    constant metres : real := real(distance'pos(trace)) / real(distance'pos(1 m));
  begin
    return integer(metres / (SPEED_OF_LIGHT * real(FR4_VELOCITY)) * 1.0E15) * 1 fs;
  end function propagation;

  function to_linear(g : gain_db) return real is
  begin
    return 10.0 ** (real(g) / 20.0);
  end function to_linear;

  function scale(level : voltage; r : ratio) return voltage is
  begin
    return integer(real(level / 1 uV) * real(r)) * 1 uV;
  end function scale;

  function bits_for(n : natural) return positive is
    variable bits : positive := 1;
  begin
    while 2 ** bits <= n loop
      bits := bits + 1;
    end loop;
    return bits;
  end function bits_for;
end package body units_pkg;
