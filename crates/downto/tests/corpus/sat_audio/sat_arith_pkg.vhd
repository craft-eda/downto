package sat_arith_pkg is
  generic (
    WIDTH      : positive := 16;
    FRAC_BITS  : natural  := 15;
    CONVERGENT : boolean  := true
  );

  type round_mode_t is (TRUNCATE, HALF_UP, HALF_EVEN);
  alias RNE is HALF_EVEN [return round_mode_t];
  alias RTZ is TRUNCATE [return round_mode_t];

  constant MAX_CODE : integer := 2 ** (WIDTH - 1) - 1;
  constant MIN_CODE : integer := -(2 ** (WIDTH - 1));
  constant ONE      : integer := 2 ** FRAC_BITS;
  constant DEFAULT_ROUNDING : round_mode_t;

  subtype sample_t is integer range MIN_CODE to MAX_CODE;

  function sat(x : integer) return sample_t;
  function sat_add(a, b : sample_t) return sample_t;
  function mul(a, b : sample_t; mode : round_mode_t) return sample_t;
  function mul(a, b : sample_t) return sample_t;
  function from_real(r : real) return sample_t;
  procedure accumulate(variable acc : inout integer; a, b : in sample_t);
end package sat_arith_pkg;

package body sat_arith_pkg is
  function pick_rounding return round_mode_t is
  begin
    if CONVERGENT then
      return RNE;
    end if;
    return HALF_UP;
  end function;

  constant DEFAULT_ROUNDING : round_mode_t := pick_rounding;

  function sat(x : integer) return sample_t is
  begin
    if x > MAX_CODE then
      return MAX_CODE;
    elsif x < MIN_CODE then
      return MIN_CODE;
    end if;
    return x;
  end function sat;

  function sat_add(a, b : sample_t) return sample_t is
  begin
    return sat(a + b);
  end function;

  function shift_round(x : integer; mode : round_mode_t) return integer is
    constant HALF : integer := ONE / 2;
    variable q, r : integer;
  begin
    q := x / ONE;
    r := x - q * ONE;
    if r < 0 then
      q := q - 1;
      r := r + ONE;
    end if;
    case mode is
      when TRUNCATE => null;
      when HALF_UP =>
        if r >= HALF then
          q := q + 1;
        end if;
      when HALF_EVEN =>
        if r > HALF or (r = HALF and q mod 2 = 1) then
          q := q + 1;
        end if;
    end case;
    return q;
  end function shift_round;

  function mul(a, b : sample_t; mode : round_mode_t) return sample_t is
  begin
    return sat(shift_round(a * b, mode));
  end function;

  function mul(a, b : sample_t) return sample_t is
  begin
    return mul(a, b, DEFAULT_ROUNDING);
  end function;

  function from_real(r : real) return sample_t is
  begin
    return sat(integer(r * real(ONE)));
  end function;

  procedure accumulate(variable acc : inout integer; a, b : in sample_t) is
  begin
    acc := acc + a * b;
  end procedure;
end package body sat_arith_pkg;
