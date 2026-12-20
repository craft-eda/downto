library ieee;
use ieee.std_logic_1164.all;

package cache_geometry is
  constant LINE_BYTES : positive := 32;
  constant WAYS       : positive := 4;
  constant SETS       : positive := 128;
  constant OFFSET_LSB : natural  := -1;
  constant INDEX_BITS : natural  := 7;
end package cache_geometry;

library ieee;
use ieee.std_logic_1164.all;
use work.cache_geometry.all;

entity tag_store is
  port (
    clk  : in  std_ulogic;
    addr : in  std_ulogic_vector(31 downto 0);
    hit  : out std_ulogic
  );
end entity tag_store;

architecture rtl of tag_store is
  signal index : std_ulogic_vector(INDEX_BITS - 1 downto 0);
begin
  index <= addr(INDEX_BITS + 4 downto 5);
  hit   <= '0';
end architecture rtl;
