library dsp;
use dsp.math_util.all;

package geometry_pkg is
  generic (
    DEPTH : positive
  );
  constant LENGTH      : positive := DEPTH;
  constant EXACT_SHIFT : boolean := is_pow2(DEPTH);
  constant SHIFT       : natural := clog2(DEPTH);
  subtype fill_t is natural range 0 to DEPTH;
end package geometry_pkg;

library dsp;

package window_pkg is
  generic (
    package geom is new dsp.geometry_pkg generic map (<>)
  );
  type window_t is record
    pushed : geom.fill_t;
    primed : boolean;
  end record;
  constant RESET_WINDOW : window_t := (pushed => 0, primed => false);
  constant FULL_WINDOW  : window_t := (pushed => geom.LENGTH, primed => true);
end package window_pkg;
