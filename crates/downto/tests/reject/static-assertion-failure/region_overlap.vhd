package mem_map is
  type region is record
    base : natural;
    size : natural;
  end record;
  type region_list is array (natural range <>) of region;
  constant REGIONS : region_list;
end package mem_map;

package body mem_map is
  function checked(r : region_list) return region_list is
  begin
    for i in r'low + 1 to r'high loop
      assert r(i).base >= r(i - 1).base + r(i - 1).size
        report "memory regions overlap" severity failure;
    end loop;
    return r;
  end function;

  constant REGIONS : region_list := checked((
    (base => 16#0000#, size => 16#4000#),
    (base => 16#3000#, size => 16#1000#),
    (base => 16#8000#, size => 16#0100#)));
end package body mem_map;

use work.mem_map.all;

entity bus_decoder is
  port (addr : in natural; sel : out natural);
end entity bus_decoder;

architecture rtl of bus_decoder is
begin
  sel <= 0 when addr < REGIONS(1).base else 1 when addr < REGIONS(2).base else 2;
end architecture rtl;
