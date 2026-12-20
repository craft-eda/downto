-- Direct-form reference for the CIC decimator: the impulse response of N
-- cascaded boxcar filters of length R, applied as an FIR.
library cic_lib;
use cic_lib.cic_pkg.all;

package cic_ref_pkg is
  function boxcar_cascade(stages : positive; ratio : positive) return integer_vector;
  function fir_at(h : integer_vector; x : integer_vector; n : natural) return integer;
  function dc_gain(stages : positive; ratio : positive) return positive;
end package cic_ref_pkg;

package body cic_ref_pkg is
  function convolve(a : integer_vector; b : integer_vector) return integer_vector is
    variable r : integer_vector(0 to a'length + b'length - 2) := (others => 0);
    alias aa : integer_vector(0 to a'length - 1) is a;
    alias bb : integer_vector(0 to b'length - 1) is b;
  begin
    for i in aa'range loop
      for j in bb'range loop
        r(i + j) := r(i + j) + aa(i) * bb(j);
      end loop;
    end loop;
    return r;
  end function convolve;

  function boxcar_cascade(stages : positive; ratio : positive) return integer_vector is
    constant BOX : integer_vector(0 to ratio - 1) := (others => 1);
  begin
    if stages = 1 then
      return BOX;
    end if;
    return convolve(boxcar_cascade(stages - 1, ratio), BOX);
  end function boxcar_cascade;

  function fir_at(h : integer_vector; x : integer_vector; n : natural) return integer is
    alias hh : integer_vector(0 to h'length - 1) is h;
    variable sum : integer := 0;
  begin
    taps : for i in hh'range loop
      exit taps when i > n;
      next taps when hh(i) = 0;
      sum := sum + hh(i) * x(x'low + n - i);
    end loop taps;
    return sum;
  end function fir_at;

  function dc_gain(stages : positive; ratio : positive) return positive is
  begin
    return ratio ** stages;
  end function dc_gain;
end package body cic_ref_pkg;
