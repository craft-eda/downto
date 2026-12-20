library ieee;
use ieee.std_logic_1164.all;

entity edge_timer is
  port (
    clk   : in  std_ulogic;
    start : in  std_ulogic;
    ticks : out natural
  );
end entity edge_timer;

architecture rtl of edge_timer is
  signal count : natural(15 downto 0) := 0;
begin
  run : process (clk) is
  begin
    if rising_edge(clk) then
      if start = '1' then
        count <= 0;
      else
        count <= count + 1;
      end if;
    end if;
  end process run;
  ticks <= count;
end architecture rtl;
