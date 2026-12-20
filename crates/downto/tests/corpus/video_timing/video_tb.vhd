-- Checks every cycle of several frames against the timing table and the
-- reference patterns.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library video_lib;
use video_lib.video_pkg.all;

entity video_tb is
  generic (
    MODE        : natural  := 0;
    PATTERN_SEL : natural  := 0;
    FRAMES      : positive := 2);
end entity video_tb;

architecture sim of video_tb is
  constant T       : timing_t  := MODES(MODE);
  constant PATTERN : pattern_t := to_pattern(PATTERN_SEL);
  constant PERIOD  : time      := 10 ns;

  signal clk              : std_ulogic := '0';
  signal rst              : std_ulogic := '1';
  signal hsync, vsync, de : std_ulogic;
  signal frame_start      : std_ulogic;
  signal x, y             : natural;
  signal pixel            : rgb_t;
  signal done             : boolean    := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : entity video_lib.video_top
    generic map (MODE => MODE, PATTERN_SEL => PATTERN_SEL)
    port map (
      clk => clk, rst => rst, hsync => hsync, vsync => vsync, de => de,
      x => x, y => y, pixel => pixel, frame_start => frame_start);

  check : process is
    variable expected  : rgb_t;
    variable in_h_sync : boolean;
    variable in_v_sync : boolean;
    variable last_hs   : std_ulogic;
    variable pulses    : natural := 0;
    variable pixels    : natural := 0;
    variable lit       : natural := 0;
  begin
    report "video_tb: mode " & T.name & ", pattern " & pattern_t'image(PATTERN);
    wait for 3 * PERIOD;
    wait until falling_edge(clk);
    rst <= '0';
    -- frame_start is high throughout reset; skip to the next frame.
    wait until rising_edge(clk) and frame_start = '0';
    loop
      wait until rising_edge(clk);
      exit when frame_start = '1';
    end loop;
    last_hs := level(T.h, false);
    for frame in 1 to FRAMES loop
      for line in 0 to total(T.v) - 1 loop
        for col in 0 to total(T.h) - 1 loop
          assert x = col and y = line
            report "position " & natural'image(x) & "," & natural'image(y)
                   & " expected " & natural'image(col) & "," & natural'image(line)
            severity failure;
          assert (frame_start = '1') = (col = 0 and line = 0)
            report "frame_start at " & natural'image(col) & "," & natural'image(line)
            severity failure;
          in_h_sync := col >= sync_start(T.h) and col < sync_end(T.h);
          in_v_sync := line >= sync_start(T.v) and line < sync_end(T.v);
          assert hsync = level(T.h, in_h_sync)
            report "hsync wrong at column " & natural'image(col) severity failure;
          assert vsync = level(T.v, in_v_sync)
            report "vsync wrong at line " & natural'image(line) severity failure;
          if hsync /= last_hs and hsync = level(T.h, true) then
            pulses := pulses + 1;
          end if;
          last_hs := hsync;
          if col < T.h.active and line < T.v.active then
            assert de = '1' report "de low inside the active area" severity failure;
            expected := reference_pixel(PATTERN, T, col, line);
            assert pixel = expected
              report "pixel " & natural'image(col) & "," & natural'image(line) & " is "
                     & image(pixel) & ", expected " & image(expected)
              severity failure;
            pixels := pixels + 1;
            if pixel /= BLACK then
              lit := lit + 1;
            end if;
          else
            assert de = '0' report "de high in blanking" severity failure;
            assert pixel = BLACK report "blanking not black" severity failure;
          end if;
          wait until rising_edge(clk);
        end loop;
      end loop;
    end loop;
    assert pixels = FRAMES * T.h.active * T.v.active
      report "pixel count " & natural'image(pixels) severity failure;
    assert pulses = FRAMES * total(T.v)
      report "hsync pulses " & natural'image(pulses) severity failure;
    assert lit > 0 report "pattern is entirely black" severity failure;
    report "video_timing: PASS";
    done <= true;
    std.env.finish;
  end process check;
end architecture sim;
