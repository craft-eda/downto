library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package bits_pkg is
  function log2_ceil(n : positive) return natural;
  function reverse(v : std_ulogic_vector) return std_ulogic_vector;
  constant \all-ones\ : std_ulogic_vector(63 downto 0) := 64X"FFFF_FFFF_FFFF_FFFF";
  constant \all-zero\ : std_ulogic_vector(63 downto 0) := 64D"0";
end package bits_pkg;

package body bits_pkg is
  function log2_ceil(n : positive) return natural is
  begin
    if n = 1 then
      return 0;
    end if;
    return 1 + log2_ceil((n + 1) / 2);
  end function;

  function reverse(v : std_ulogic_vector) return std_ulogic_vector is
    variable r : std_ulogic_vector(v'reverse_range);
  begin
    for i in v'range loop
      r(i) := v(i);
    end loop;
    return r;
  end function;
end package body bits_pkg;

context base_ctx is
  library ieee;
  use ieee.std_logic_1164.all;
  use ieee.numeric_std.all;
  library base_lib;
  use base_lib.bits_pkg.all;
end context base_ctx;
