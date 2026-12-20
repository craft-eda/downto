-- Affine scaling y = x * gain + offset in single precision through
-- ieee.float_pkg, with a running sum of squares for level metering.
library ieee;
use ieee.std_logic_1164.all;
use ieee.float_pkg.all;

entity float_scaler is
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    x         : in  float32;
    gain      : in  float32;
    offset    : in  float32;
    out_valid : out std_ulogic;
    y         : out float32;
    energy    : out float32
  );
end entity float_scaler;

architecture behavioural of float_scaler is
  constant ZERO : float32 := to_float(0.0, 8, 23);
  signal acc : float32 := ZERO;
begin
  scale : process (clk) is
    variable prod : float32;
    variable sum  : float32;
  begin
    if rising_edge(clk) then
      out_valid <= '0';
      if rst = '1' then
        acc <= ZERO;
      elsif in_valid = '1' then
        prod := x * gain;
        sum  := prod + offset;
        y    <= sum;
        acc  <= acc + sum * sum;
        out_valid <= '1';
      end if;
    end if;
  end process scale;
  energy <= acc;
end architecture behavioural;
