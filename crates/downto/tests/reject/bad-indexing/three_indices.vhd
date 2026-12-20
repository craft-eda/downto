package lut3d is
  type cube_t is array (0 to 3, 0 to 3) of natural;
  function blend(c : cube_t; r, g, b : natural) return natural;
end package lut3d;

package body lut3d is
  function blend(c : cube_t; r, g, b : natural) return natural is
  begin
    return (c(r, g) + c(g, b, r)) / 2;
  end function;
end package body lut3d;

use work.lut3d.all;

entity colour_map is
  generic (R : natural := 1; G : natural := 2; B : natural := 3);
end entity colour_map;

architecture rtl of colour_map is
  function ramp return cube_t is
    variable c : cube_t;
  begin
    for i in 0 to 3 loop
      for j in 0 to 3 loop
        c(i, j) := 16 * i + j;
      end loop;
    end loop;
    return c;
  end function;
  constant LEVEL : natural := blend(ramp, R, G, B);
begin
end architecture rtl;
