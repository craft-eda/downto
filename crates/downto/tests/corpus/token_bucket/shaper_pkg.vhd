-- Units and fixed-point token arithmetic for a token-bucket traffic shaper.
package shaper_pkg is
  type bit_rate is range 0 to 2_000_000_000
    units
      bps;
      kbps = 1000 bps;
      mbps = 1000 kbps;
      gbps = 1000 mbps;
    end units bit_rate;

  type byte_count is range 0 to 1_000_000_000
    units
      byte;
      kib = 1024 byte;
      mib = 1024 kib;
    end units byte_count;

  -- Tokens are bytes scaled by 2 ** FRAC.
  constant FRAC : natural := 12;
  subtype tokens_t is natural;

  -- Tokens earned per clock period at RATE.
  function increment (rate : bit_rate; period : time) return tokens_t;
  function to_tokens (b : byte_count) return tokens_t;
  function bytes (n : natural) return byte_count;
  function whole_bytes (t : tokens_t) return natural;

  -- Bytes a conforming source may have sent after ELAPSED: the burst plus
  -- what the rate allows.
  function allowance (rate : bit_rate; burst : byte_count; elapsed : time) return real;
end package shaper_pkg;

package body shaper_pkg is
  function increment (rate : bit_rate; period : time) return tokens_t is
    constant BITS_PER_SECOND : real := real(rate / 1 bps);
    constant SECONDS         : real := real(period / 1 ps) * 1.0e-12;
  begin
    return integer(BITS_PER_SECOND * SECONDS / 8.0 * real(2 ** FRAC));
  end function increment;

  function to_tokens (b : byte_count) return tokens_t is
  begin
    return (b / byte) * 2 ** FRAC;
  end function to_tokens;

  function bytes (n : natural) return byte_count is
  begin
    return n * byte;
  end function bytes;

  function whole_bytes (t : tokens_t) return natural is
  begin
    return t / 2 ** FRAC;
  end function whole_bytes;

  function allowance (rate : bit_rate; burst : byte_count; elapsed : time) return real is
  begin
    return real(burst / byte) + real(rate / 1 bps) * real(elapsed / 1 ns) * 1.0e-9 / 8.0;
  end function allowance;
end package body shaper_pkg;
