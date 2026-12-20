-- Quarter-wave sine table and quadrant folding for a direct digital
-- synthesiser. Table entries sit half a step off the axes, so the four
-- quadrants mirror exactly.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;

package nco_pkg is
  type lut_t is array (natural range <>) of integer;

  function quarter_lut(addr_bits : positive; amp_bits : positive) return lut_t;
  function amplitude(amp_bits : positive) return real;
  -- Exact table value for a full-cycle index of addr_bits + 2 bits.
  function ideal_sine(index : natural; addr_bits : positive; amp_bits : positive) return real;
  -- Frequency control word for a tone of the given period at the clock period.
  function tuning_word(tone, clock : time; acc_bits : positive) return unsigned;

  attribute rom_style : string;
  attribute latency   : natural;
end package nco_pkg;

package body nco_pkg is
  function amplitude(amp_bits : positive) return real is
  begin
    return 2.0 ** (amp_bits - 1) - 1.0;
  end function amplitude;

  function quarter_lut(addr_bits : positive; amp_bits : positive) return lut_t is
    constant N : positive := 2 ** addr_bits;
    variable t : lut_t(0 to N - 1);
  begin
    for k in t'range loop
      t(k) := integer(round(amplitude(amp_bits) * sin(MATH_PI_OVER_2 * (real(k) + 0.5) / real(N))));
    end loop;
    return t;
  end function quarter_lut;

  function ideal_sine(index : natural; addr_bits : positive; amp_bits : positive) return real is
    constant FULL : real := 2.0 ** (addr_bits + 2);
  begin
    return amplitude(amp_bits) * sin(MATH_2_PI * (real(index) + 0.5) / FULL);
  end function ideal_sine;

  function tuning_word(tone, clock : time; acc_bits : positive) return unsigned is
    constant RATIO : real := real(clock / 1 fs) / real(tone / 1 fs);
  begin
    return to_unsigned(integer(round(RATIO * 2.0 ** 30)), 31) & to_unsigned(0, acc_bits - 31);
  end function tuning_word;
end package body nco_pkg;
