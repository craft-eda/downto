package pixel_pkg is
  type channel is range 0 to 255;
  type pixel is record
    r, g, b : channel;
  end record;
  function luma(p : pixel) return channel;
end package pixel_pkg;

package body pixel_pkg is
  function luma(p : pixel) return channel is
  begin
    return channel((299 * integer(p.r) + 587 * integer(p.g) + 114 * integer(p.b)) / 1000);
  end function;
end package body pixel_pkg;

use work.pixel_pkg.all;

entity grey_conv is
  port (rgb : in pixel; grey : out channel);
end entity grey_conv;

architecture rtl of grey_conv is
  alias level_t : integer is channel;
  signal level : level_t;
begin
  level <= luma(rgb);
  grey  <= level;
end architecture rtl;
