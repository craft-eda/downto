package pacing_pkg is
  type pace is range 0 to 1_000_000
    units
      tick;
      stride = 2.5 tick;
      beat = 10 tick;
    end units;
  constant TEMPO : pace := 4 beat;
  function beats(p : pace) return natural;
  function slower(p : pace; by : positive) return pace;
end package pacing_pkg;

package body pacing_pkg is
  function beats(p : pace) return natural is
  begin
    return p / beat;
  end function;
  function slower(p : pace; by : positive) return pace is
  begin
    return p * by;
  end function;
end package body pacing_pkg;
