package math_util is
  function log2_ceil(n : positive) return natural;
  function is_pow2(n : positive) return boolean;
end package math_util;

package body math_util is
  function log2_ceil(n : positive) return natural is
    variable bits : natural := 0;
  begin
    while 2 ** bits < n loop
      bits := bits + 1;
    end loop;
    return bits;
  end function;

  function is_pow2(n : positive) return boolean is
  begin
    return 2 ** log2_ceil(n) = n;
  end function;
end package body math_util;
