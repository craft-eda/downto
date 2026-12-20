-- Hand-written single-precision field handling: packing, classification and
-- integer conversion with round-to-nearest-even, independent of float_pkg.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.float_pkg.all;

package fp_fields_pkg is
  constant EXP_BITS  : positive := 8;
  constant FRAC_BITS : positive := 23;
  constant BIAS      : positive := 2 ** (EXP_BITS - 1) - 1;

  subtype word_t is std_ulogic_vector(EXP_BITS + FRAC_BITS downto 0);

  type fp_fields is record
    sign     : std_ulogic;
    exponent : unsigned(EXP_BITS - 1 downto 0);
    fraction : unsigned(FRAC_BITS - 1 downto 0);
  end record fp_fields;

  function unpack(w : word_t) return fp_fields;
  function pack(f : fp_fields) return word_t;
  function classify(w : word_t) return valid_fpstate;
  -- Index of the most significant '1', or -1 for zero.
  function msb_index(v : unsigned) return integer;
  function int_to_word(x : signed) return word_t;
  function describe(w : word_t) return string;
end package fp_fields_pkg;

package body fp_fields_pkg is
  function unpack(w : word_t) return fp_fields is
  begin
    return (sign     => w(w'high),
            exponent => unsigned(w(w'high - 1 downto FRAC_BITS)),
            fraction => unsigned(w(FRAC_BITS - 1 downto 0)));
  end function unpack;

  function pack(f : fp_fields) return word_t is
  begin
    return f.sign & std_ulogic_vector(f.exponent) & std_ulogic_vector(f.fraction);
  end function pack;

  function classify(w : word_t) return valid_fpstate is
    constant f        : fp_fields := unpack(w);
    constant zero_fr  : boolean := f.fraction = 0;
    variable neg      : boolean := f.sign = '1';
    variable state    : valid_fpstate;
  begin
    case? std_ulogic_vector(f.exponent) is
      when "11111111" =>
        if zero_fr then
          state := neg_inf when neg else pos_inf;
        elsif f.fraction(f.fraction'high) = '1' then
          -- float_pkg names a set leading fraction bit "nan" (signalling).
          state := nan;
        else
          state := quiet_nan;
        end if;
      when "00000000" =>
        if zero_fr then
          state := neg_zero when neg else pos_zero;
        else
          state := neg_denormal when neg else pos_denormal;
        end if;
      when others =>
        state := neg_normal when neg else pos_normal;
    end case?;
    return state;
  end function classify;

  function msb_index(v : unsigned) return integer is
  begin
    scan : for i in v'range loop
      if v(i) = '1' then
        return i;
      end if;
    end loop scan;
    return -1;
  end function msb_index;

  function int_to_word(x : signed) return word_t is
    constant N     : positive := x'length;
    variable mag   : unsigned(N - 1 downto 0);
    variable wide  : signed(N downto 0);
    variable p     : integer;
    variable f     : fp_fields;
    variable shift : natural;
    variable kept  : unsigned(N - 1 downto 0);
    variable rest  : unsigned(N - 1 downto 0);
    variable half  : unsigned(N - 1 downto 0);
    variable mant  : unsigned(FRAC_BITS + 1 downto 0);  -- carry, hidden bit, fraction
  begin
    f.sign := x(x'high);
    if x(x'high) = '1' then
      -- Negate one bit wider so that the most negative value survives.
      wide := -resize(x, N + 1);
      mag  := unsigned(wide(N - 1 downto 0));
    else
      mag := unsigned(x);
    end if;
    p := msb_index(mag);
    if p < 0 then
      return (others => '0');
    end if;
    if p <= FRAC_BITS then
      mant := resize(shift_left(resize(mag, FRAC_BITS + 2), FRAC_BITS - p), FRAC_BITS + 2);
    else
      shift := p - FRAC_BITS;
      kept  := shift_right(mag, shift);
      rest  := mag and (shift_left(to_unsigned(1, N), shift) - 1);
      half  := shift_left(to_unsigned(1, N), shift - 1);
      mant  := resize(kept, FRAC_BITS + 2);
      if rest > half or (rest = half and kept(0) = '1') then
        mant := mant + 1;
      end if;
      if mant(FRAC_BITS + 1) = '1' then
        mant := shift_right(mant, 1);
        p    := p + 1;
      end if;
    end if;
    f.exponent := to_unsigned(BIAS + p, EXP_BITS);
    f.fraction := mant(FRAC_BITS - 1 downto 0);
    return pack(f);
  end function int_to_word;

  function describe(w : word_t) return string is
    constant f : fp_fields := unpack(w);
  begin
    return "s=" & std_ulogic'image(f.sign) & " e=" & integer'image(to_integer(f.exponent))
           & " f=" & to_hstring(f.fraction);
  end function describe;
end package body fp_fields_pkg;
