library ieee;
use ieee.std_logic_1164.all;

package ring_pkg is
  generic (
    DEPTH : positive;
    WIDTH : positive := 8
  );
  subtype word_t is std_ulogic_vector(WIDTH - 1 downto 0);
  type ring_t is array (0 to DEPTH - 1) of word_t;
  function next_index(i : natural) return natural;
end package ring_pkg;

package body ring_pkg is
  function next_index(i : natural) return natural is
  begin
    return (i + 1) mod DEPTH;
  end function;
end package body ring_pkg;

library ieee;
use ieee.std_logic_1164.all;

entity trace_ring is
  port (clk, capture : in std_ulogic; sample : in std_ulogic_vector(15 downto 0); last : out std_ulogic_vector(15 downto 0));
end entity trace_ring;

architecture rtl of trace_ring is
  package ring16 is new work.ring_pkg generic map (WIDTH => 16);
  use ring16.all;
  signal ring : ring_t := (others => (others => '0'));
  signal head : natural range 0 to ring_t'length - 1 := 0;
begin
  store : process (clk) is
  begin
    if rising_edge(clk) and capture = '1' then
      ring(head) <= sample;
      head       <= next_index(head);
    end if;
  end process store;
  last <= ring(head);
end architecture rtl;
