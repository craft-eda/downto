-- Shared declarations for the cascaded integrator-comb decimator.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package cic_pkg is
  -- Ceiling of the base-two logarithm, at least one.
  function clog2(n : positive) return positive;

  -- Register growth of an N-stage CIC with decimation R and unit delay.
  function cic_growth(stages : positive; ratio : positive) return natural;

  -- Width of the internal accumulators.
  function acc_width(in_width : positive; stages : positive; ratio : positive) return positive;

  -- A user attribute recording the intended stage role, for documentation.
  attribute stage_role : string;

  type stage_kind is (integrator, comb, decimator, output_reg);
  type stage_count_array is array (stage_kind) of natural;

  constant NO_STAGES : stage_count_array := (others => 0);

  function describe(counts : stage_count_array) return string;
end package cic_pkg;

package body cic_pkg is
  function clog2(n : positive) return positive is
    variable bits  : positive := 1;
    variable reach : positive := 2;
  begin
    while reach < n loop
      bits  := bits + 1;
      reach := reach * 2;
    end loop;
    return bits;
  end function clog2;

  function cic_growth(stages : positive; ratio : positive) return natural is
  begin
    if ratio = 1 then
      return 0;
    end if;
    return stages * clog2(ratio);
  end function cic_growth;

  function acc_width(in_width : positive; stages : positive; ratio : positive) return positive is
  begin
    return in_width + cic_growth(stages, ratio);
  end function acc_width;

  function describe(counts : stage_count_array) return string is
    variable text : string(1 to 64) := (others => ' ');
    variable last : natural := 0;
    procedure append(s : string) is
    begin
      text(last + 1 to last + s'length) := s;
      last := last + s'length;
    end procedure append;
  begin
    for k in stage_kind loop
      if counts(k) /= 0 then
        append(stage_kind'image(k)(1 to 3) & "=" & integer'image(counts(k)) & " ");
      end if;
    end loop;
    return text(1 to last);
  end function describe;
end package body cic_pkg;
