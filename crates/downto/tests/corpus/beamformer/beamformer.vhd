library ieee;
use ieee.std_logic_1164.all;
use ieee.math_real.all;
use ieee.float_pkg.all;
use work.beam_pkg.all;

-- Narrowband delay-and-sum beamformer for a uniform linear array. The
-- steering weights are computed from the beam fan at elaboration time.
entity beamformer is
  generic (
    CHANNELS    : positive := 8;
    BEAMS       : positive := 5;
    SAMPLE_BITS : positive range 4 to 14 := 12;
    SPAN_DEG    : natural range 0 to 160 := 60
  );
  port (
    clk        : in  std_ulogic;
    -- Analog reference of the converters; passed through to the board model.
    vref       : linkage std_ulogic;
    valid      : in  std_ulogic;
    samples    : in  sample_array(0 to CHANNELS - 1);
    mode       : in  std_ulogic_vector(1 downto 0);
    fixed_beam : in  natural range 0 to BEAMS - 1;
    power      : out power_array(0 to BEAMS - 1);
    best       : out natural range 0 to BEAMS - 1;
    best_valid : out std_ulogic
  );
end entity beamformer;

architecture rtl of beamformer is
  constant SPAN       : real := real(SPAN_DEG) * MATH_PI / 180.0;
  constant W          : weight_matrix := weights(BEAMS, CHANNELS, SPAN);
  constant FULL_SCALE : real := 2.0 ** (SAMPLE_BITS - 1);
  constant SHIFT      : positive := COEF_BITS - 1;
begin
  assert W'length(1) = BEAMS and W'length(2) = CHANNELS severity failure;
  -- The strongest weight must still fit the coefficient format.
  assert abs real(W(0, 0).re) <= real(COEF_ONE) severity failure;
  assert 2.0 * FULL_SCALE * real(COEF_ONE) < real(integer'high)
    report "accumulator would overflow" severity failure;

  form : process (clk) is
    variable acc    : cint;
    variable p      : natural;
    variable level  : power_array(0 to BEAMS - 1);
    variable argmax : natural range 0 to BEAMS - 1;
  begin
    if rising_edge(clk) then
      best_valid <= '0';
      if valid = '1' then
        argmax := 0;
        for b in 0 to BEAMS - 1 loop
          acc := (0, 0);
          for c in 0 to CHANNELS - 1 loop
            acc.re := acc.re + samples(c).re * W(b, c).re - samples(c).im * W(b, c).im;
            acc.im := acc.im + samples(c).re * W(b, c).im + samples(c).im * W(b, c).re;
          end loop;
          acc      := (acc.re / 2 ** SHIFT, acc.im / 2 ** SHIFT);
          p        := magnitude2(acc);
          level(b) := to_float(p, exponent_width => 8, fraction_width => 23);
          if level(b) > level(argmax) then
            argmax := b;
          end if;
        end loop;
        power <= level;
        with mode select
          best <= argmax when "00",
                  fixed_beam when "01",
                  unaffected when others;
        best_valid <= '1' when mode ?= "0-" else '0';
      end if;
    end if;
  end process form;
end architecture rtl;
