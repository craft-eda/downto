-- Procedures meant for concurrent calls: each runs once per event on its
-- signal parameters and must not wait.
library ieee;
use ieee.std_logic_1164.all;

package monitor_pkg is
  -- Counts rising edges of `s` into `n`.
  procedure count_rises (signal s : in std_ulogic; signal n : inout natural);
  -- A pulse of `s` that ends shorter than `min_width` counts as a glitch.
  -- `s_late` is a delayed copy of `s`: a subprogram may not read the implicit
  -- signals of its own signal parameters, so the caller passes it.
  procedure count_glitches (
    signal s         : in std_ulogic;
    signal s_late    : in std_ulogic;
    constant min_width : in time;
    signal n         : inout natural);
  -- The vector must be one-hot whenever it changes.
  procedure check_onehot (signal v : in std_ulogic_vector; constant name : in string);
  function is_onehot (v : std_ulogic_vector) return boolean;
end package monitor_pkg;

package body monitor_pkg is
  procedure count_rises (signal s : in std_ulogic; signal n : inout natural) is
  begin
    if s'event and s = '1' and s'last_value = '0' then
      n <= n + 1;
    end if;
  end procedure count_rises;

  procedure count_glitches (
    signal s         : in std_ulogic;
    signal s_late    : in std_ulogic;
    constant min_width : in time;
    signal n         : inout natural) is
  begin
    -- At an event of s, the delayed copy still holds the previous level, so
    -- its last event is the start of the pulse that just ended.
    if s'event and s_late'last_event < min_width then
      n <= n + 1;
    end if;
  end procedure count_glitches;

  function is_onehot (v : std_ulogic_vector) return boolean is
    variable ones : natural := 0;
  begin
    for i in v'range loop
      if v(i) = '1' then
        ones := ones + 1;
      elsif v(i) /= '0' then
        return false;
      end if;
    end loop;
    return ones = 1;
  end function is_onehot;

  procedure check_onehot (signal v : in std_ulogic_vector; constant name : in string) is
  begin
    assert not v'event or is_onehot(v)
      report name & " is not one-hot: " & to_string(v) severity failure;
  end procedure check_onehot;
end package body monitor_pkg;
