library ieee;
use ieee.std_logic_1164.all;

entity dual_ram_wrapper is
  port (
    clk  : in  std_ulogic;
    we   : in  std_ulogic;
    addr : in  natural range 0 to 15;
    din  : in  std_ulogic_vector(7 downto 0);
    dout : out std_ulogic_vector(7 downto 0)
  );
end entity dual_ram_wrapper;

architecture rtl of dual_ram_wrapper is
  attribute placement : string;
  attribute placement of mem_proc : label is "RAMB_X0Y0";
  type ram_t is array (0 to 15) of std_ulogic_vector(7 downto 0);
  signal ram : ram_t := (others => (others => '0'));
begin
  ram_proc : process (clk) is
  begin
    if rising_edge(clk) then
      if we = '1' then
        ram(addr) <= din;
      end if;
      dout <= ram(addr);
    end if;
  end process ram_proc;
end architecture rtl;
