-- Rounding and saturation helpers, including a generic function that is
-- instantiated per output width.
package fir_arith_pkg is
  -- Arithmetic shift right with round-half-up.
  function round_shift(x : integer; shift : natural) return integer;

  function saturate
    generic (WIDTH : positive)
    parameter (x : integer) return integer;

  function clamp(x : integer; width : positive) return integer;

  function sat12 is new saturate generic map (WIDTH => 12);
  function sat16 is new saturate generic map (WIDTH => 16);
end package fir_arith_pkg;

package body fir_arith_pkg is
  function round_shift(x : integer; shift : natural) return integer is
    variable half : integer;
    variable sum  : integer;
  begin
    if shift = 0 then
      return x;
    end if;
    half := 2 ** (shift - 1);
    sum  := x + half;
    -- Floor division by a power of two for both signs.
    if sum >= 0 then
      return sum / 2 ** shift;
    else
      return -((-sum + 2 ** shift - 1) / 2 ** shift);
    end if;
  end function round_shift;

  function saturate
    generic (WIDTH : positive)
    parameter (x : integer) return integer is
    constant HI : integer := 2 ** (WIDTH - 1) - 1;
    constant LO : integer := -2 ** (WIDTH - 1);
  begin
    if x > HI then
      return HI;
    elsif x < LO then
      return LO;
    end if;
    return x;
  end function saturate;

  function clamp(x : integer; width : positive) return integer is
    constant HI : integer := 2 ** (width - 1) - 1;
    constant LO : integer := -2 ** (width - 1);
  begin
    if x > HI then
      return HI;
    elsif x < LO then
      return LO;
    else
      return x;
    end if;
  end function clamp;
end package body fir_arith_pkg;
