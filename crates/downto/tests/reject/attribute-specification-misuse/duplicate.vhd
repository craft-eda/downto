library ieee;
use ieee.std_logic_1164.all;

entity cdc_pair is
  port (
    clk_dst : in  std_ulogic;
    async_a : in  std_ulogic;
    async_b : in  std_ulogic;
    sync_a  : out std_ulogic;
    sync_b  : out std_ulogic
  );
end entity cdc_pair;

architecture rtl of cdc_pair is
  attribute async_reg : boolean;
  signal meta_a, meta_b : std_ulogic_vector(1 downto 0) := "00";
  attribute async_reg of meta_a : signal is true;
  attribute async_reg of meta_a : signal is true;
begin
  sync : process (clk_dst) is
  begin
    if rising_edge(clk_dst) then
      meta_a <= meta_a(0) & async_a;
      meta_b <= meta_b(0) & async_b;
    end if;
  end process sync;
  sync_a <= meta_a(1);
  sync_b <= meta_b(1);
end architecture rtl;
