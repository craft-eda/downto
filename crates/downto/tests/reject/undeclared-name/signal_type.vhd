library ieee;
use ieee.std_logic_1164.all;

entity regfile is
  generic (NREGS : positive := 8; WIDTH : positive := 16);
  port (
    clk   : in  std_ulogic;
    we    : in  std_ulogic;
    waddr : in  natural range 0 to NREGS - 1;
    wdata : in  std_ulogic_vector(WIDTH - 1 downto 0);
    raddr : in  natural range 0 to NREGS - 1;
    rdata : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity regfile;

architecture rtl of regfile is
  subtype word_type is std_ulogic_vector(WIDTH - 1 downto 0);
  type reg_array is array (0 to NREGS - 1) of word_t;
  signal regs : reg_array := (others => (others => '0'));
begin
  write : process (clk) is
  begin
    if rising_edge(clk) then
      if we = '1' then
        regs(waddr) <= wdata;
      end if;
    end if;
  end process write;
  rdata <= regs(raddr);
end architecture rtl;
