library ieee;
use ieee.std_logic_1164.all;

entity reset_tree is
  port (
    clk     : in  std_ulogic;
    rst_in  : in  std_ulogic;
    rst_out : out std_ulogic_vector(15 downto 0)
  );
end entity reset_tree;

architecture rtl of reset_tree is
  attribute max_fanout : natural;
  signal rst_sync : std_ulogic_vector(1 downto 0) := "11";
  attribute max_fanout of rst_sync : signal is "16";
begin
  sync : process (clk) is
  begin
    if rising_edge(clk) then
      rst_sync <= rst_sync(0) & rst_in;
    end if;
  end process sync;
  rst_out <= (others => rst_sync(1));
end architecture rtl;
