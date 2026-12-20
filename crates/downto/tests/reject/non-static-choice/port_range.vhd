library ieee;
use ieee.std_logic_1164.all;

entity window_cmp is
  port (
    low_lim : in  natural range 0 to 1023;
    value   : in  natural range 0 to 1023;
    inside  : out std_ulogic
  );
end entity window_cmp;

architecture rtl of window_cmp is
begin
  classify : process (all) is
  begin
    case value is
      when 0 to 99         => inside <= '0';
      when low_lim to 1023 => inside <= '1';
      when others          => inside <= '0';
    end case;
  end process classify;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity window_top is
end entity window_top;

architecture sim of window_top is
  signal v : natural range 0 to 1023 := 0;
  signal i : std_ulogic;
begin
  u : entity work.window_cmp port map (low_lim => 500, value => v, inside => i);
end architecture sim;
