package fifo_math is
  function log2_exact(n : positive) return natural;
end package fifo_math;

package body fifo_math is
  function log2_exact(n : positive) return natural is
    variable bits : natural := 0;
  begin
    while 2 ** bits < n loop
      bits := bits + 1;
    end loop;
    assert 2 ** bits = n report "depth must be a power of two" severity failure;
    return bits;
  end function;
end package body fifo_math;

library ieee;
use ieee.std_logic_1164.all;
use work.fifo_math.all;

entity ring_fifo is
  generic (DEPTH : positive := 100);
  port (clk : in std_ulogic; push, pop : in std_ulogic; empty : out std_ulogic);
end entity ring_fifo;

architecture rtl of ring_fifo is
  constant PTR_BITS : natural := log2_exact(DEPTH);
  signal rd, wr     : natural range 0 to DEPTH - 1 := 0;
begin
  rd    <= (rd + 1) mod DEPTH when pop = '1' and rising_edge(clk);
  wr    <= (wr + 1) mod DEPTH when push = '1' and rising_edge(clk);
  empty <= '1' when rd = wr else '0';
end architecture rtl;
