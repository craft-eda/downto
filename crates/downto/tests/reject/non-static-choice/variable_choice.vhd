library ieee;
use ieee.std_logic_1164.all;

entity burst_counter is
  port (
    clk   : in  std_ulogic;
    rst   : in  std_ulogic;
    beat  : in  std_ulogic;
    last  : out std_ulogic
  );
end entity burst_counter;

architecture rtl of burst_counter is
begin
  count : process (clk) is
    variable n     : natural range 0 to 15 := 0;
    variable limit : natural range 0 to 15 := 7;
  begin
    if rising_edge(clk) then
      last <= '0';
      if rst = '1' then
        n := 0;
      elsif beat = '1' then
        case n is
          when limit => last <= '1'; n := 0;
          when others => n := n + 1;
        end case;
      end if;
    end if;
  end process count;
end architecture rtl;
