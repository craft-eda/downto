library ieee;
use ieee.std_logic_1164.all;

entity edge_counter is
  port (
    clk   : in  std_ulogic;
    din   : in  std_ulogic;
    edges : out natural
  );
end entity edge_counter;

architecture rtl of edge_counter is
begin
  count : process (clk) is
    variable last  : std_ulogic := '0';
    variable total : natural := 0;
  begin
    if rising_edge(clk) then
      if last'event then
        total := total + 1;
      end if;
      last  := din;
      edges <= total;
    end if;
  end process count;
end architecture rtl;
