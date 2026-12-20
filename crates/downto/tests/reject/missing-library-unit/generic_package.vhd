library ieee;
use ieee.std_logic_1164.all;

package ring_types is
  generic (DEPTH : positive);
  subtype index_t is natural range 0 to DEPTH - 1;
  function next_index(i : index_t) return index_t;
end package ring_types;

package body ring_types is
  function next_index(i : index_t) return index_t is
  begin
    return (i + 1) mod DEPTH;
  end function;
end package body ring_types;

library ieee;
use ieee.std_logic_1164.all;

package tx_ring is new work.ring_type generic map (DEPTH => 16);

library ieee;
use ieee.std_logic_1164.all;
use work.tx_ring.all;

entity tx_scheduler is
  port (clk, advance : in std_ulogic; slot : out natural range 0 to 15);
end entity tx_scheduler;

architecture rtl of tx_scheduler is
  signal current : index_t := 0;
begin
  process (clk) is
  begin
    if rising_edge(clk) and advance = '1' then
      current <= next_index(current);
    end if;
  end process;
  slot <= current;
end architecture rtl;
