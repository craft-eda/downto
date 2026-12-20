package reduce_gpkg is
  generic (
    type elem_t;
    IDENTITY : elem_t;
    function combine(a, b : elem_t) return elem_t
  );
  type elem_array is array (natural range <>) of elem_t;
  function reduce(v : elem_array) return elem_t;
end package reduce_gpkg;

package body reduce_gpkg is
  function reduce(v : elem_array) return elem_t is
    variable acc : elem_t := IDENTITY;
  begin
    for i in v'range loop
      acc := combine(acc, v(i));
    end loop;
    return acc;
  end function;
end package body reduce_gpkg;

entity lane_sum is
  port (a, b, c, d : in integer; total : out integer);
end entity lane_sum;

architecture rtl of lane_sum is
  package int_reduce is new work.reduce_gpkg
    generic map (elem_t => integer, IDENTITY => 0, combine => "and");
begin
  total <= int_reduce.reduce((a, b, c, d));
end architecture rtl;
