package geometry is
  type point is record
    x, y : integer;
  end record;

  function translate(p : point; dx : integer := 0; dy : integer := 0) return point;
end package geometry;

package body geometry is
  function translate(p : point; dx : integer := 0; dy : integer := 0) return point is
  begin
    return (x => p.x + dx, y => p.y + dy);
  end function;
end package body geometry;

use work.geometry.all;

entity sprite_pos is
  generic (START_X : integer := 10; START_Y : integer := 20);
end entity sprite_pos;

architecture sim of sprite_pos is
  constant ORIGIN : point := (START_X, START_Y);
  constant MOVED  : point := translate(ORIGIN, dx => 4, dx => 2);
begin
  assert MOVED.x = START_X + 4 severity failure;
end architecture sim;
