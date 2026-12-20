library ieee;
use ieee.std_logic_1164.all;

entity reset_sync is
  generic (STAGES : positive := 3);
  port (
    clk  : in  std_ulogic;
    arst : in  std_ulogic;
    rst  : out std_ulogic
  );
end entity reset_sync;

architecture rtl of reset_sync is
  constant ASSERTED : std_ulogic := '1';
  signal chain      : std_ulogic_vector(STAGES - 1 downto 0) := (others => '1');
begin
  sync : process (clk, ASSERTED) is
  begin
    if arst = ASSERTED then
      chain <= (others => '1');
    elsif rising_edge(clk) then
      chain <= chain(STAGES - 2 downto 0) & '0';
    end if;
  end process sync;
  rst <= chain(STAGES - 1);
end architecture rtl;
