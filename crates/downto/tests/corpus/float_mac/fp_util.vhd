library fp_lib;
context fp_lib.fp_ctx;

package fp_util is
  subtype \fp-bits\ is std_ulogic_vector(31 downto 0);

  constant FP_ONE      : float32;
  constant FP_ZERO     : float32;
  constant \FP-INF\    : \fp-bits\;
  constant CANON_NAN   : \fp-bits\ := 32X"7FC0_0000";
  constant SIGN_MASK   : \fp-bits\ := 1B"1" & 31X"0";

  function from_bits(b : \fp-bits\) return float32;
  function to_bits(f : float32) return \fp-bits\;
  function is_special(b : \fp-bits\) return boolean;
  function ulp_distance(a, b : \fp-bits\) return natural;
end package fp_util;

package body fp_util is
  constant FP_ONE   : float32 := to_float(1.0, float32'high, -float32'low);
  constant FP_ZERO  : float32 := (others => '0');
  constant \FP-INF\ : \fp-bits\ := 9UX"FF" & 23X"0";

  function from_bits(b : \fp-bits\) return float32 is
  begin
    return to_float(std_logic_vector(b), float32'high, -float32'low);
  end function;

  function to_bits(f : float32) return \fp-bits\ is
  begin
    return std_ulogic_vector(to_slv(f));
  end function;

  function is_special(b : \fp-bits\) return boolean is
  begin
    return b(30 downto 23) = 8X"FF";
  end function;

  function ulp_distance(a, b : \fp-bits\) return natural is
  begin
    return to_integer(abs (signed('0' & a(30 downto 0)) - signed('0' & b(30 downto 0))));
  end function;
end package body fp_util;
