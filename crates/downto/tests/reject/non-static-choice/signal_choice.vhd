library ieee;
use ieee.std_logic_1164.all;

entity match_unit is
  port (
    clk     : in  std_ulogic;
    pattern : in  natural range 0 to 255;
    sample  : in  natural range 0 to 255;
    hit     : out std_ulogic
  );
end entity match_unit;

architecture rtl of match_unit is
begin
  compare : process (clk) is
  begin
    if rising_edge(clk) then
      case sample is
        when 0       => hit <= '0';
        when pattern => hit <= '1';
        when others  => hit <= '0';
      end case;
    end if;
  end process compare;
end architecture rtl;
