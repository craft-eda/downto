package plane_pkg is
  type point_t is record
    x : integer;
    y : integer;
  end record;
  constant ORIGIN : point_t := point_t((0, 0));
  function moved(p : point_t; dx, dy : integer) return point_t;
  function distance(a, b : point_t) return natural;
end package plane_pkg;

package body plane_pkg is
  function moved(p : point_t; dx, dy : integer) return point_t is
  begin
    return (p.x + dx, p.y + dy);
  end function;
  function distance(a, b : point_t) return natural is
  begin
    return abs (a.x - b.x) + abs (a.y - b.y);
  end function;
end package body plane_pkg;
