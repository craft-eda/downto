library ieee;
use ieee.std_logic_1164.all;

package dma_types is
  type desc_t is record
    addr  : std_ulogic_vector;
    count : std_ulogic_vector;
    last  : std_ulogic;
  end record;
end package dma_types;

library ieee;
use ieee.std_logic_1164.all;
use work.dma_types.all;

entity desc_fetch is
  generic (
    ADDR_W  : positive := 32;
    COUNT_W : positive := 12
  );
  port (
    clk   : in  std_ulogic;
    load  : in  std_ulogic;
    raw   : in  std_ulogic_vector(ADDR_W + COUNT_W downto 0);
    addr  : out std_ulogic_vector(ADDR_W - 1 downto 0);
    count : out std_ulogic_vector(COUNT_W - 1 downto 0);
    last  : out std_ulogic
  );
end entity desc_fetch;

architecture rtl of desc_fetch is
  subtype local_desc_t is desc_t(addr(ADDR_W - 1 downto 0), count(COUNT_W - 1 downto 0));
  constant IDLE : local_desc_t := (addr => (others => '0'), count => (COUNT_W downto 0 => '0'), last => '1');
  signal cur : local_desc_t := IDLE;
begin
  fetch : process (clk) is
  begin
    if rising_edge(clk) and load = '1' then
      cur.addr  <= raw(ADDR_W + COUNT_W downto COUNT_W + 1);
      cur.count <= raw(COUNT_W downto 1);
      cur.last  <= raw(0);
    end if;
  end process fetch;
  addr  <= cur.addr;
  count <= cur.count;
  last  <= cur.last;
end architecture rtl;
