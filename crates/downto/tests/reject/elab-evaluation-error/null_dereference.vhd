package tap_list is
  type node;
  type node_ptr is access node;
  type node is record
    tap  : natural;
    next_node : node_ptr;
  end record;
  impure function tap_mask(count : natural) return natural;
end package tap_list;

package body tap_list is
  impure function tap_mask(count : natural) return natural is
    variable head, cur : node_ptr := null;
    variable mask      : natural := 0;
  begin
    for i in 1 to count loop
      head := new node'(tap => 2 * i, next_node => head);
    end loop;
    cur := head;
    for i in 0 to 3 loop
      mask := mask + 2 ** cur.tap;
      cur  := cur.next_node;
    end loop;
    return mask;
  end function;
end package body tap_list;

library ieee;
use ieee.std_logic_1164.all;
use work.tap_list.all;

entity lfsr_taps is
  generic (TAPS : natural := 3);
  port (clk : in std_ulogic; q : out natural);
end entity lfsr_taps;

architecture rtl of lfsr_taps is
  constant MASK : natural := tap_mask(TAPS);
begin
  q <= MASK when rising_edge(clk);
end architecture rtl;
