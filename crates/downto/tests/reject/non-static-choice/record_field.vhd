library ieee;
use ieee.std_logic_1164.all;

package dev_cfg is
  type dev_map is record
    uart_id  : natural;
    timer_id : natural;
  end record;
end package dev_cfg;

library ieee;
use ieee.std_logic_1164.all;
use work.dev_cfg.all;

entity dev_router is
  port (
    map_in : in  dev_map;
    dev_id : in  natural range 0 to 31;
    to_uart, to_timer : out std_ulogic
  );
end entity dev_router;

architecture rtl of dev_router is
begin
  route : process (all) is
  begin
    to_uart  <= '0';
    to_timer <= '0';
    case dev_id is
      when map_in.uart_id => to_uart <= '1';
      when others => to_timer <= '1';
    end case;
  end process route;
end architecture rtl;
