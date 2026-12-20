-- Video timing parameters, colours and reference test patterns.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package video_pkg is
  type polarity_t is (active_high, active_low);

  -- One axis of a raster: visible pixels, then front porch, sync, back porch.
  type axis_timing_t is record
    active : positive;
    front  : positive;
    sync   : positive;
    back   : positive;
    pol    : polarity_t;
  end record axis_timing_t;

  type timing_t is record
    name : string(1 to 8);
    h    : axis_timing_t;
    v    : axis_timing_t;
  end record timing_t;

  type timing_table_t is array (natural range <>) of timing_t;

  constant MODES : timing_table_t := (
    0 => (name => "tiny_8x8",
          h    => (16, 2, 3, 4, active_high),
          v    => (8, 1, 2, 2, active_high)),
    1 => (name => "small_ng",
          h    => (active => 24, front => 3, sync => 4, back => 5, pol => active_low),
          v    => (active => 10, front => 2, sync => 2, back => 3, pol => active_low)),
    2 => (name => "vga_640 ",
          h    => (640, 16, 96, 48, active_low),
          v    => (480, 10, 2, 33, active_low)),
    3 => (name => "svga_800",
          h    => (pol => active_high, active => 800, front => 40, sync => 128, back => 88),
          v    => (pol => active_high, active => 600, front => 1, sync => 4, back => 23)));

  function total (a : axis_timing_t) return positive;
  function sync_start (a : axis_timing_t) return natural;
  function sync_end (a : axis_timing_t) return natural;
  -- Level of a sync output, given whether the counter lies in the sync window.
  function level (a : axis_timing_t; in_sync : boolean) return std_ulogic;

  subtype channel_t is unsigned(7 downto 0);

  type rgb_t is record
    r, g, b : channel_t;
  end record rgb_t;

  constant BLACK : rgb_t := (others => (others => '0'));
  constant WHITE : rgb_t := (others => (others => '1'));

  type pattern_t is (bars, checker, gradient, crosshatch);

  type bar_colors_t is array (0 to 7) of rgb_t;

  constant BAR_COLORS : bar_colors_t := (
    0 => WHITE,
    1 => (x"FF", x"FF", x"00"),
    2 => (x"00", x"FF", x"FF"),
    3 => (r => x"00", g => x"FF", b => x"00"),
    4 => (r | b => x"FF", g => x"00"),
    5 => (r => x"FF", others => x"00"),
    6 => (b => x"FF", others => x"00"),
    7 => BLACK);

  function bar_width (t : timing_t) return positive;
  function reference_pixel (p : pattern_t; t : timing_t; x, y : natural) return rgb_t;
  function to_pattern (n : natural) return pattern_t;
  function image (c : rgb_t) return string;
end package video_pkg;

package body video_pkg is
  function total (a : axis_timing_t) return positive is
  begin
    return a.active + a.front + a.sync + a.back;
  end function total;

  function sync_start (a : axis_timing_t) return natural is
  begin
    return a.active + a.front;
  end function sync_start;

  function sync_end (a : axis_timing_t) return natural is
  begin
    return a.active + a.front + a.sync;
  end function sync_end;

  function level (a : axis_timing_t; in_sync : boolean) return std_ulogic is
  begin
    if in_sync = (a.pol = active_high) then
      return '1';
    else
      return '0';
    end if;
  end function level;

  function bar_width (t : timing_t) return positive is
  begin
    if t.h.active < 8 then
      return 1;
    end if;
    return t.h.active / 8;
  end function bar_width;

  function scale (num, den : natural) return channel_t is
    variable d : positive := 1;
  begin
    if den > 1 then
      d := den - 1;
    end if;
    return to_unsigned((num * 255) / d, channel_t'length);
  end function scale;

  function reference_pixel (p : pattern_t; t : timing_t; x, y : natural) return rgb_t is
    variable v   : rgb_t := BLACK;
    variable bar : natural;
  begin
    case p is
      when bars =>
        bar := x / bar_width(t);
        if bar > BAR_COLORS'high then
          bar := BAR_COLORS'high;
        end if;
        v := BAR_COLORS(bar);
      when checker =>
        if ((x / 4) mod 2 = 1) xor ((y / 4) mod 2 = 1) then
          v := WHITE;
        end if;
      when gradient =>
        v.r := scale(x, t.h.active);
        v.g := scale(y, t.v.active);
        v.b := not v.r;
      when crosshatch =>
        if x mod 8 = 0 or y mod 8 = 0 or x = t.h.active - 1 or y = t.v.active - 1 then
          v := (r | g => x"FF", b => x"40");
        end if;
    end case;
    return v;
  end function reference_pixel;

  function to_pattern (n : natural) return pattern_t is
  begin
    return pattern_t'val(n mod (pattern_t'pos(pattern_t'high) + 1));
  end function to_pattern;

  function image (c : rgb_t) return string is
  begin
    return "(" & to_hstring(c.r) & "," & to_hstring(c.g) & "," & to_hstring(c.b) & ")";
  end function image;
end package body video_pkg;
