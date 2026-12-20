library ieee;
use ieee.std_logic_1164.all;

entity edge_detect is
  generic (CHANNELS : positive := 4);
  port (
    clk   : in  std_ulogic;
    level : in  std_ulogic_vector(CHANNELS - 1 downto 0);
    rise  : out std_ulogic_vector(CHANNELS - 1 downto 0)
  );
end entity edge_detect;

architecture rtl of edge_detect is
  signal prev : std_ulogic_vector(CHANNELS - 1 downto 0) := (others => '0');
begin
  per_channel : for ch in 0 to CHANNELS - 1 generate
    detect : process (clk, ch) is
    begin
      if rising_edge(clk) then
        prev(ch) <= level(ch);
        rise(ch) <= level(ch) and not prev(ch);
      end if;
    end process detect;
  end generate per_channel;
end architecture rtl;
