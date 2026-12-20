package board_units is
  type distance is range 0 to 1_000_000_000
    units
      um;
      mm = 1000 um;
      cm = 10 mm;
    end units;

  type flight_time is range 0 to 1_000_000
    units
      ps_unit;
      ns_unit = 1000 ps_unit;
    end units;

  constant PS_PER_CM : natural := 67;
  constant TRACE_LENGTH : distance := 120 ns_unit;
  function delay_of(d : distance) return flight_time;
end package board_units;

package body board_units is
  function delay_of(d : distance) return flight_time is
  begin
    return (d / 1 mm) * PS_PER_CM / 10 * 1 ps_unit;
  end function;
end package body board_units;
