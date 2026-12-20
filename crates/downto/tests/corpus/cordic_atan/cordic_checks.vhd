-- Instances of the tolerance checker for angles (with wrap-around at pi)
-- and for plain real magnitudes.
library ieee;
use ieee.math_real.all;

package cordic_metrics is
  function angle_distance(a, b : real) return real;
  function abs_distance(a, b : real) return real;
  function real_image(v : real) return string;
end package cordic_metrics;

package body cordic_metrics is
  function angle_distance(a, b : real) return real is
    variable d : real := abs (a - b);
  begin
    if d > MATH_PI then
      d := MATH_2_PI - d;
    end if;
    return d;
  end function angle_distance;

  function abs_distance(a, b : real) return real is
  begin
    return abs (a - b);
  end function abs_distance;

  function real_image(v : real) return string is
  begin
    return real'image(v);
  end function real_image;
end package body cordic_metrics;

library ieee;
use work.cordic_metrics.all;
package angle_check is new work.tolerance_g
  generic map (value_t => real, distance => angle_distance, image => real_image,
               KIND_NAME => "angle");

library ieee;
use work.cordic_metrics.all;
package magnitude_check is new work.tolerance_g
  generic map (value_t => real, distance => abs_distance, image => real_image,
               KIND_NAME => "magnitude");
