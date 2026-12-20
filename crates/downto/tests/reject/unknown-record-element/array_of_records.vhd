library ieee;
use ieee.std_logic_1164.all;

entity csr_bank is
  generic (REGS : positive := 4);
  port (
    clk   : in  std_ulogic;
    we    : in  std_ulogic;
    sel   : in  natural range 0 to REGS - 1;
    wdata : in  std_ulogic_vector(31 downto 0);
    dirty : out std_ulogic_vector(REGS - 1 downto 0)
  );
end entity csr_bank;

architecture rtl of csr_bank is
  type csr_t is record
    val     : std_ulogic_vector(31 downto 0);
    changed : std_ulogic;
  end record;
  type csr_array is array (0 to REGS - 1) of csr_t;
  signal csrs : csr_array := (others => (val => (others => '0'), changed => '0'));
begin
  write : process (clk) is
  begin
    if rising_edge(clk) and we = '1' then
      csrs(sel).value   <= wdata;
      csrs(sel).changed <= '1';
    end if;
  end process write;

  flags : for i in 0 to REGS - 1 generate
    dirty(i) <= csrs(i).changed;
  end generate flags;
end architecture rtl;
