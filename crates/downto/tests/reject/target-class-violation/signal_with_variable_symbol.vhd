library ieee;
use ieee.std_logic_1164.all;

entity edge_detect is
  port (
    clk  : in  std_ulogic;
    sig  : in  std_ulogic;
    rise : out std_ulogic;
    fall : out std_ulogic
  );
end entity edge_detect;

architecture rtl of edge_detect is
  signal last : std_ulogic := '0';
begin
  detect : process (clk) is
  begin
    if rising_edge(clk) then
      rise := sig and not last;
      fall <= last and not sig;
      last <= sig;
    end if;
  end process detect;
end architecture rtl;
