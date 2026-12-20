-- Sync generator and pattern generator with the sync outputs delayed to
-- line up with the registered pixel.
library ieee;
use ieee.std_logic_1164.all;
use work.video_pkg.all;

entity video_top is
  generic (
    MODE        : natural := 0;
    PATTERN_SEL : natural := 0);
  port (
    clk, rst         : in  std_ulogic;
    hsync, vsync, de : out std_ulogic;
    x, y             : out natural;
    pixel            : out rgb_t;
    frame_start      : out std_ulogic);
end entity video_top;

architecture rtl of video_top is
  constant T       : timing_t := MODES(MODE);
  signal hs, vs, d : std_ulogic;
  signal ls, fs    : std_ulogic;
  signal xs, ys    : natural;
begin
  assert MODE <= MODES'high
    report "video_top: no mode " & natural'image(MODE) severity failure;

  sync : entity work.sync_gen
    generic map (TIMING => T)
    port map (
      clk => clk, rst => rst, enable => '1',
      hsync => hs, vsync => vs, de => d, x => xs, y => ys,
      line_start => ls, frame_start => fs);

  pattern : entity work.pattern_gen
    generic map (TIMING => T, PATTERN => to_pattern(PATTERN_SEL))
    port map (clk, d, xs, ys, pixel);

  align : process (clk) is
  begin
    if rising_edge(clk) then
      hsync       <= hs;
      vsync       <= vs;
      de          <= d;
      x           <= xs;
      y           <= ys;
      frame_start <= fs;
    end if;
  end process align;
end architecture rtl;
