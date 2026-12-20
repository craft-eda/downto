package power_units_pkg is
  type power is range 0 to integer'high
    units
      uW;
      mW = 1000 uW;
      W  = 1000 mW;
    end units power;

  type voltage is range -100_000_000 to 100_000_000
    units
      uV;
      mV = 1000 uV;
      V  = 1000 mV;
    end units voltage;

  type celsius is range -55.0 to 150.0;
  type ratio is range 0.0 to 1.0;

  type rail_t is (CORE, IO, ANALOG, MEMORY);
  type rail_volts_t is array (rail_t) of voltage;
  type rail_power_t is array (rail_t) of power;

  constant NOMINAL : rail_volts_t := (CORE => 900 mV, IO => 3.3 V, ANALOG => 1.8 V, MEMORY => 1.2 V);

  type sample_t is record
    rail  : rail_t;
    volts : voltage;
    amps  : real;
    temp  : celsius;
  end record;

  type sample_file is file of sample_t;
  type text_log is file of string;

  function to_power(level : voltage; amps : real) return power;
  function derate(p : power; t : celsius) return power;
  function efficiency(load, total : power) return ratio;
  function next_rail(r : rail_t) return rail_t;

  type energy_meter is protected
    procedure add(rail : rail_t; p : power; dt : time);
    impure function joules(rail : rail_t) return real;
    impure function hottest return rail_t;
  end protected energy_meter;
end package power_units_pkg;

package body power_units_pkg is
  function to_power(level : voltage; amps : real) return power is
  begin
    return integer(real(level / uV) * amps) * uW;
  end function;

  function derate(p : power; t : celsius) return power is
    constant KNEE : celsius := 85.0;
  begin
    if t <= KNEE then
      return p;
    end if;
    return integer(real(p / uW) * (1.0 + 0.004 * real(t - KNEE))) * uW;
  end function;

  function efficiency(load, total : power) return ratio is
  begin
    if total = 0 uW then
      return ratio'high;
    end if;
    return ratio(real(load / uW) / real(total / uW));
  end function;

  function next_rail(r : rail_t) return rail_t is
  begin
    if r = rail_t'high then
      return rail_t'low;
    end if;
    return rail_t'rightof(r);
  end function;

  type energy_meter is protected body
    type totals_t is array (rail_t) of real;
    variable totals : totals_t := (others => 0.0);

    procedure add(rail : rail_t; p : power; dt : time) is
    begin
      totals(rail) := totals(rail) + real(p / uW) * 1.0e-6 * real(dt / 1 ps) * 1.0e-12;
    end procedure;

    impure function joules(rail : rail_t) return real is
    begin
      return totals(rail);
    end function;

    impure function hottest return rail_t is
      variable best : rail_t := rail_t'low;
    begin
      for r in rail_t loop
        if totals(r) > totals(best) then
          best := r;
        end if;
      end loop;
      return best;
    end function;
  end protected body energy_meter;
end package body power_units_pkg;
