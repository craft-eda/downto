package timing_pkg is
  type capacitance is range 0 to 2_000_000_000
    units
      aF;
      pF = 1_000_000 aF;
      nF = 1000 pF;
    end units capacitance;

  type resistance is range 0.0 to 1.0e12;
  subtype drive_strength is resistance range 10.0 to 1.0e5;

  type corner is (FAST, TYPICAL, SLOW);
  type derating_table is array (corner) of real;
  constant DERATE : derating_table := (FAST => 0.8, TYPICAL => 1.0, SLOW => 1.35);

  -- Path annotations consumed by timing-aware flows.
  group pin_pair is (signal, signal);
  group reg_bank is (signal <>);
  group port_bundle is (signal <>);

  function rc_delay(r : resistance; c : capacitance; at : corner := TYPICAL) return time;
  function stage_budget(period : time; stages : positive) return time;
end package timing_pkg;

package body timing_pkg is
  function rc_delay(r : resistance; c : capacitance; at : corner := TYPICAL) return time is
    -- 1 ohm * 1 aF = 1e-18 s = 1e-6 ps.
    constant PICOS : real := real(r) * real(c / 1 aF) * 1.0e-6 * DERATE(at);
  begin
    return integer(PICOS) * 1 ps;
  end function;

  function stage_budget(period : time; stages : positive) return time is
  begin
    return period / stages;
  end function;
end package body timing_pkg;
