library ieee;
use ieee.std_logic_1164.all;

package axis_pkg is
  type direction_t is (PASSTHROUGH, UPSIZE, DOWNSIZE);

  function direction(in_bytes, out_bytes : positive) return direction_t;
  function ratio(in_bytes, out_bytes : positive) return positive;
end package axis_pkg;

package body axis_pkg is
  function direction(in_bytes, out_bytes : positive) return direction_t is
  begin
    if in_bytes = out_bytes then
      return PASSTHROUGH;
    elsif in_bytes < out_bytes then
      assert out_bytes mod in_bytes = 0 report "non-integral upsize ratio" severity failure;
      return UPSIZE;
    else
      assert in_bytes mod out_bytes = 0 report "non-integral downsize ratio" severity failure;
      return DOWNSIZE;
    end if;
  end function;

  function ratio(in_bytes, out_bytes : positive) return positive is
  begin
    return maximum(in_bytes, out_bytes) / minimum(in_bytes, out_bytes);
  end function;
end package body axis_pkg;
