-- First-order DC blocker y[n] = x[n] - x[n-1] + R * y[n-1] in sfixed with a
-- saturating, rounding output; followed by a gain stage in a second entity.
library ieee;
use ieee.std_logic_1164.all;
use ieee.fixed_float_types.all;
use ieee.fixed_pkg.all;
library cond_lib;
use cond_lib.fixed_types_pkg.all;

entity dc_blocker is
  generic (POLE : real := 0.99);
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    x         : in  sample_t;
    out_valid : out std_ulogic;
    y         : out sample_t
  );
end entity dc_blocker;

architecture rtl of dc_blocker is
  constant R : coef_t := to_sfixed(POLE, coef_t'high, coef_t'low);
  signal x1, y1 : sample_t := (others => '0');
begin
  assert POLE > 0.0 and POLE < 1.0
    report "dc_blocker: pole " & real'image(POLE) & " outside (0, 1)" severity failure;

  filter : process (clk) is
    variable diff : sfixed(1 downto -15);
    variable fb   : sfixed(2 downto -29);
    variable next_y : sample_t;
  begin
    if rising_edge(clk) then
      out_valid <= '0';
      if rst = '1' then
        x1 <= (others => '0');
        y1 <= (others => '0');
      elsif in_valid = '1' then
        diff   := x - x1;
        fb     := R * y1;
        next_y := to_sample_sat(diff + fb);
        x1 <= x;
        y1 <= next_y;
        y  <= next_y;
        out_valid <= '1';
      end if;
    end if;
  end process filter;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use ieee.fixed_float_types.all;
use ieee.fixed_pkg.all;
library cond_lib;
use cond_lib.fixed_types_pkg.all;

entity gain_stage is
  port (
    clk       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    x         : in  sample_t;
    gain      : in  gain_t;
    out_valid : out std_ulogic;
    y         : out sample_t;
    clipped   : out std_ulogic
  );
end entity gain_stage;

architecture rtl of gain_stage is
begin
  amplify : process (clk) is
    variable g     : sfixed(4 downto -8);
    variable wide  : sfixed(5 downto -23);
  begin
    if rising_edge(clk) then
      out_valid <= in_valid;
      if in_valid = '1' then
        g    := to_sfixed(gain);
        wide := x * g;
        y    <= to_sample_sat(wide);
        clipped <= '1' when wide > to_sfixed(SAMPLE_MAX, wide) or wide < to_sfixed(-1.0, wide)
                   else '0';
      end if;
    end if;
  end process amplify;
end architecture rtl;
