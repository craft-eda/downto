package gray_pkg is
  constant WIDTH    : positive := 6;
  constant MAX_GRAY : natural := to_gray(2 ** WIDTH - 1);
  function to_gray(b : natural) return natural;
  function from_gray(g : natural) return natural;
end package gray_pkg;

package body gray_pkg is
  function to_gray(b : natural) return natural is
    variable result, n : natural := 0;
    variable weight : natural := 1;
    variable bit_b, prev : natural := 0;
  begin
    n := b;
    for i in 0 to 30 loop
      bit_b := n mod 2;
      n := n / 2;
      if bit_b /= n mod 2 then
        result := result + weight;
      end if;
      weight := weight * 2;
      exit when n = 0;
    end loop;
    return result;
  end function;

  function from_gray(g : natural) return natural is
    variable result : natural := 0;
    variable shifted : natural := g;
  begin
    while shifted /= 0 loop
      result := result + shifted;
      shifted := shifted / 2;
    end loop;
    return result;
  end function;
end package body gray_pkg;
