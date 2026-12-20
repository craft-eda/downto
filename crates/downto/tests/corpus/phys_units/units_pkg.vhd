-- Physical types for clocking, wiring and energy estimates, with the
-- conversions between them that the tick generator and the energy meter
-- need.
package units_pkg is
  type frequency_t is range 0 to 1E12
    units
      Hz;
      kHz = 1000 Hz;
      MHz = 1000 kHz;
      GHz = 1000 MHz;
    end units frequency_t;

  type length_t is range 0 to 1E12
    units
      nm;
      um = 1000 nm;
      mm = 1000 um;
      cm = 10 mm;
      m  = 100 cm;
      mil = 25400 nm;  -- A thousandth of an inch.
    end units length_t;

  type energy_t is range 0 to 1E15
    units
      fJ;
      pJ = 1000 fJ;
      nJ = 1000 pJ;
      uJ = 1000 nJ;
    end units energy_t;

  subtype audio_rate_t is frequency_t range 8 kHz to 192 kHz;

  -- Signals travel about 150 mm per ns on a printed circuit board.
  constant DELAY_PER_MM : time := 6667 fs;

  function period_of (f : frequency_t) return time;
  function cycles_per (fast, slow : frequency_t) return positive;
  function flight_time (len : length_t) return time;
  -- Average power in microwatts of `e` spent over `t`.
  function microwatts (e : energy_t; t : time) return natural;
  function scale (e : energy_t; percent : natural) return energy_t;
end package units_pkg;

package body units_pkg is
  function period_of (f : frequency_t) return time is
  begin
    assert f >= 1 kHz report "period_of: frequency below 1 kHz" severity failure;
    return 1 ms / (f / 1 kHz);
  end function period_of;

  function cycles_per (fast, slow : frequency_t) return positive is
  begin
    return fast / slow;
  end function cycles_per;

  function flight_time (len : length_t) return time is
  begin
    return (len / 1 um) * DELAY_PER_MM / 1000;
  end function flight_time;

  function microwatts (e : energy_t; t : time) return natural is
  begin
    -- 1 pJ per 1 us is 1 uW.
    return (e / 1 pJ) / (t / 1 us);
  end function microwatts;

  function scale (e : energy_t; percent : natural) return energy_t is
  begin
    return e * percent / 100;
  end function scale;
end package body units_pkg;
