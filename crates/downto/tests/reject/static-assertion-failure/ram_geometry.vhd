package soc_memory is
  function exact_log2(n : positive) return natural;
  constant RAM_WORDS : positive := 3000;
  constant ADDR_BITS : natural;
end package soc_memory;

package body soc_memory is
  function exact_log2(n : positive) return natural is
    variable bits : natural := 0;
  begin
    while 2 ** bits < n loop
      bits := bits + 1;
    end loop;
    assert 2 ** bits = n report "RAM size must be a power of two" severity failure;
    return bits;
  end function;

  constant ADDR_BITS : natural := exact_log2(RAM_WORDS);
end package body soc_memory;

library ieee;
use ieee.std_logic_1164.all;
use work.soc_memory.all;

entity sram_port is
  port (
    clk  : in  std_ulogic;
    addr : in  std_ulogic_vector(ADDR_BITS - 1 downto 0);
    we   : in  std_ulogic;
    hit  : out std_ulogic
  );
end entity sram_port;

architecture rtl of sram_port is
begin
  hit <= we when rising_edge(clk);
end architecture rtl;
