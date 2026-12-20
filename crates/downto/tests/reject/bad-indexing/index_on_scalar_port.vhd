library ieee;
use ieee.std_logic_1164.all;

entity reset_sync is
  generic (STAGES : positive := 3);
  port (
    clk     : in  std_ulogic;
    arst_n  : in  std_ulogic;
    rst_out : out std_ulogic
  );
end entity reset_sync;

architecture rtl of reset_sync is
  signal chain : std_ulogic_vector(STAGES - 1 downto 0) := (others => '0');
begin
  sync : process (clk, arst_n) is
  begin
    if arst_n(0) = '0' then
      chain <= (others => '0');
    elsif rising_edge(clk) then
      chain <= chain(STAGES - 2 downto 0) & '1';
    end if;
  end process sync;

  rst_out <= not chain(STAGES - 1);
end architecture rtl;
