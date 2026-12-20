library ieee;
use ieee.std_logic_1164.all;
use work.math_util.clog2;

entity ptr_fifo is
  generic (DEPTH : positive := 32; WIDTH : positive := 8);
  port (
    clk, push, pop : in std_ulogic;
    din   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    dout  : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity ptr_fifo;

architecture rtl of ptr_fifo is
  constant PTR_BITS : natural := log2_ceil(DEPTH);
  type ram_t is array (0 to 2 ** PTR_BITS - 1) of std_ulogic_vector(WIDTH - 1 downto 0);
  signal ram    : ram_t;
  signal rd, wr : natural range 0 to 2 ** PTR_BITS - 1 := 0;
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if push = '1' then
        ram(wr) <= din;
        wr <= (wr + 1) mod 2 ** PTR_BITS;
      end if;
      if pop = '1' then
        rd <= (rd + 1) mod 2 ** PTR_BITS;
      end if;
    end if;
  end process;
  dout <= ram(rd);
end architecture rtl;
