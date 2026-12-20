library ieee;
use ieee.std_logic_1164.all;

package pwr_pkg is
  -- Board-level brownout comparator output, shared by every sequencer.
  signal brownout : std_ulogic := '0';

  type rail_state_t is (OFF, RAMP, GOOD, DISCHARGE);
  type rail_state_vector is array (natural range <>) of rail_state_t;

  type event_kind_t is (POWER_UP, POWER_DOWN, RAIL_FAULT, BROWNOUT_TRIP);

  type event_log_t is protected
    procedure record_event(kind : event_kind_t; rail : natural);
    impure function count(kind : event_kind_t) return natural;
    impure function last_rail return natural;
    procedure clear;
  end protected event_log_t;

  procedure read_count(variable log : inout event_log_t; kind : event_kind_t; n : out natural);

  function to_cycles(t : time; period : time) return natural;
  function ramp_cycles(ramps : time_vector; period : time) return integer_vector;
end package pwr_pkg;

package body pwr_pkg is
  type event_count_array is array (event_kind_t) of natural;

  type event_log_t is protected body
    variable counts : event_count_array := (others => 0);
    variable rail_index : natural := 0;

    procedure record_event(kind : event_kind_t; rail : natural) is
    begin
      counts(kind) := counts(kind) + 1;
      rail_index := rail;
    end procedure;

    impure function count(kind : event_kind_t) return natural is
    begin
      return counts(kind);
    end function;

    impure function last_rail return natural is
    begin
      return rail_index;
    end function;

    procedure clear is
    begin
      counts := (others => 0);
    end procedure;
  end protected body event_log_t;

  procedure read_count(variable log : inout event_log_t; kind : event_kind_t; n : out natural) is
  begin
    n := log.count(kind);
  end procedure;

  function to_cycles(t : time; period : time) return natural is
  begin
    return (t + period - 1 fs) / period;
  end function;

  function ramp_cycles(ramps : time_vector; period : time) return integer_vector is
    variable result : integer_vector(ramps'range);
  begin
    for i in ramps'range loop
      result(i) := to_cycles(ramps(i), period);
    end loop;
    return result;
  end function;
end package body pwr_pkg;
