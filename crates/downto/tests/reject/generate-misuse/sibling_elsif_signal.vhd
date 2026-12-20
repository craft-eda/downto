library ieee;
use ieee.std_logic_1164.all;

entity edge_filter is
  generic (MODE : natural range 0 to 2 := 1);
  port (
    clk   : in  std_ulogic;
    level : in  std_ulogic;
    pulse : out std_ulogic
  );
end entity edge_filter;

architecture rtl of edge_filter is
begin
  pick : if MODE = 0 generate
    pulse <= level;
  elsif MODE = 1 generate
    signal last : std_ulogic := '0';
  begin
    track : process (clk) is
    begin
      if rising_edge(clk) then
        last <= level;
      end if;
    end process track;
    pulse <= level and not last;
  else generate
    pulse <= level and last;
  end generate pick;
end architecture rtl;
