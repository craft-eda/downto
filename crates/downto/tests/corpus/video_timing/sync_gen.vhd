-- Raster counters and sync pulse generation for one timing mode.
library ieee;
use ieee.std_logic_1164.all;
use work.video_pkg.all;

entity sync_gen is
  generic (TIMING : timing_t);
  port (
    clk, rst, enable : in  std_ulogic;
    hsync, vsync, de : out std_ulogic;
    x                : out natural range 0 to total(TIMING.h) - 1;
    y                : out natural range 0 to total(TIMING.v) - 1;
    line_start       : out std_ulogic;
    frame_start      : out std_ulogic);
end entity sync_gen;

architecture rtl of sync_gen is
  constant H_TOTAL : positive := total(TIMING.h);
  constant V_TOTAL : positive := total(TIMING.v);
  signal hcount    : natural range 0 to H_TOTAL - 1 := 0;
  signal vcount    : natural range 0 to V_TOTAL - 1 := 0;
begin
  counters : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        hcount <= 0;
        vcount <= 0;
      elsif enable = '1' then
        if hcount = H_TOTAL - 1 then
          hcount <= 0;
          vcount <= 0 when vcount = V_TOTAL - 1 else vcount + 1;
        else
          hcount <= hcount + 1;
        end if;
      end if;
    end if;
  end process counters;

  hsync <= level(TIMING.h, hcount >= sync_start(TIMING.h) and hcount < sync_end(TIMING.h));
  vsync <= level(TIMING.v, vcount >= sync_start(TIMING.v) and vcount < sync_end(TIMING.v));

  de <= '1' when hcount < TIMING.h.active and vcount < TIMING.v.active else '0';

  x <= hcount;
  y <= vcount;

  line_start  <= '1' when hcount = 0 else '0';
  frame_start <= '1' when hcount = 0 and vcount = 0 else '0';
end architecture rtl;
