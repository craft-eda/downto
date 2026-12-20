package pair_gpkg is
  generic (type item_t);
  type pair_t is record
    first, second : item_t;
  end record;
  function swap(p : pair_t) return pair_t;
end package pair_gpkg;

package body pair_gpkg is
  function swap(p : pair_t) return pair_t is
  begin
    return (first => p.second, second => p.first);
  end function;
end package body pair_gpkg;

package lane_cfg is
  constant LANE_WIDTH : natural := 32;
end package lane_cfg;

use work.lane_cfg.all;
package nat_pair is new work.pair_gpkg generic map (item_t => LANE_WIDTH);

use work.nat_pair.all;

entity lane_swap is
  port (a, b : in natural; x, y : out natural);
end entity lane_swap;

architecture rtl of lane_swap is
  signal swapped : pair_t;
begin
  swapped <= swap((first => a, second => b));
  x <= swapped.first;
  y <= swapped.second;
end architecture rtl;
