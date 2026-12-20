library ieee;
use ieee.std_logic_1164.all;
use ieee.math_real.all;

entity nco is
  generic (
    CLOCK_HZ : real := 100.0e6;
    TONE_HZ  : real := 1.0e3;
    ACC_BITS : positive := 48
  );
  port (clk : in std_ulogic; phase : out natural);
end entity nco;

architecture rtl of nco is
  function increment(clock, tone : real; bits : positive) return natural is
  begin
    return natural(round(tone / clock * 2.0 ** bits));
  end function;
  constant STEP : natural := increment(CLOCK_HZ, TONE_HZ, ACC_BITS);
  signal acc    : natural := 0;
begin
  acc   <= (acc + STEP) mod 2 ** 30 when rising_edge(clk);
  phase <= acc;
end architecture rtl;
