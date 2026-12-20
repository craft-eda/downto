library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package gray_pkg is
  function to_gray(b : unsigned) return std_ulogic_vector;
  function from_gray(g : std_ulogic_vector) return unsigned;
  function log2_exact(n : positive) return natural;
end package gray_pkg;

package body gray_pkg is
  function to_gray(b : unsigned) return std_ulogic_vector is
  begin
    return std_ulogic_vector(b xor shift_right(b, 1));
  end function;

  function from_gray(g : std_ulogic_vector) return unsigned is
    alias gn : std_ulogic_vector(g'length - 1 downto 0) is g;
    variable b : unsigned(gn'range);
  begin
    b(b'high) := gn(gn'high);
    for i in gn'high - 1 downto 0 loop
      b(i) := b(i + 1) xor gn(i);
    end loop;
    return b;
  end function;

  function log2_exact(n : positive) return natural is
  begin
    for i in 0 to 30 loop
      if 2 ** i = n then
        return i;
      end if;
    end loop;
    report "depth " & integer'image(n) & " is not a power of two" severity failure;
    return 0;
  end function;
end package body gray_pkg;
