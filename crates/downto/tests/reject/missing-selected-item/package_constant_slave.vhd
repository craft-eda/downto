library ieee;
use ieee.std_logic_1164.all;

entity scratch_regs is
  generic (WORDS : positive := 16);
  port (
    clk   : in  std_ulogic;
    wr    : in  std_ulogic;
    addr  : in  work.bus_pkg.addr_t;
    wdata : in  work.bus_pkg.data_t;
    rdata : out work.bus_pkg.data_t
  );
end entity scratch_regs;

architecture rtl of scratch_regs is
  type mem_t is array (0 to WORDS - 1) of std_ulogic_vector(work.bus_pkg.ADDR_WIDTH - 1 downto 0);
  signal mem   : mem_t := (others => (others => '0'));
  signal index : natural range 0 to WORDS - 1;
begin
  index <= 0;
  access_regs : process (clk) is
  begin
    if rising_edge(clk) then
      if wr = '1' then
        mem(index) <= wdata(work.bus_pkg.ADDR_BITS - 1 downto 0);
      end if;
      rdata <= (others => '0');
      rdata(work.bus_pkg.ADDR_BITS - 1 downto 0) <= mem(index);
    end if;
  end process access_regs;
end architecture rtl;
