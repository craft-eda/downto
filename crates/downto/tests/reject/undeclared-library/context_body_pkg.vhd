package math_pkg is
  function clog2(n : positive) return natural;
end package math_pkg;

package body math_pkg is
  function clog2(n : positive) return natural is
    variable r : natural := 0;
  begin
    while 2 ** r < n loop
      r := r + 1;
    end loop;
    return r;
  end function;
end package body math_pkg;
