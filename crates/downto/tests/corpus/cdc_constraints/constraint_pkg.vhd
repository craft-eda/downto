package constraint_pkg is
  group path is (signal, signal);
  group crossing is (signal <>);
  group domain is (signal, label <>);

  attribute false_path  : boolean;
  attribute multicycle  : positive;
  attribute max_skew    : time;
  attribute domain_name : string;

  function sync_depth(mtbf_years : real; clock_mhz : real) return positive;
end package constraint_pkg;

package body constraint_pkg is
  -- Rough metastability rule of thumb: one extra flop per decade above 1e3 years at 100 MHz.
  function sync_depth(mtbf_years : real; clock_mhz : real) return positive is
    variable target : real := mtbf_years * clock_mhz / 100.0;
    variable depth  : positive := 2;
  begin
    while target > 1.0e3 loop
      target := target / 10.0;
      depth  := depth + 1;
    end loop;
    return depth;
  end function;
end package body constraint_pkg;
