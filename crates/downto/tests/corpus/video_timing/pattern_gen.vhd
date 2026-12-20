-- Test pattern generator with one cycle of latency. Colour bars use running
-- counters; the other patterns use the reference functions.
library ieee;
use ieee.std_logic_1164.all;
use work.video_pkg.all;

entity pattern_gen is
  generic (
    TIMING  : timing_t;
    PATTERN : pattern_t := bars);
  port (
    clk   : in  std_ulogic;
    de    : in  std_ulogic;
    x, y  : in  natural;
    pixel : out rgb_t);
end entity pattern_gen;

architecture rtl of pattern_gen is
  constant WIDTH : positive := bar_width(TIMING);
begin
  generate_pixel : process (clk) is
    variable bar    : natural range BAR_COLORS'range := 0;
    variable within : natural range 0 to WIDTH - 1   := 0;
  begin
    if rising_edge(clk) then
      if de = '1' then
        if x = 0 then
          bar    := 0;
          within := 0;
        elsif within = WIDTH - 1 then
          within := 0;
          if bar < BAR_COLORS'high then
            bar := bar + 1;
          end if;
        else
          within := within + 1;
        end if;
        case PATTERN is
          when bars   => pixel <= BAR_COLORS(bar);
          when others => pixel <= reference_pixel(PATTERN, TIMING, x, y);
        end case;
      else
        pixel <= BLACK;
      end if;
    end if;
  end process generate_pixel;
end architecture rtl;
