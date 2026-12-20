library ieee;
use ieee.std_logic_1164.all;

package lanes is
  type lane_array is array (natural range <>) of std_ulogic_vector(7 downto 0);
  function any_lane_active(l : lane_array) return boolean;
end package lanes;

package body lanes is
  function any_lane_active(l : lane_array) return boolean is
  begin
    for i in lane_array'range loop
      if l(i) /= x"00" then
        return true;
      end if;
    end loop;
    return false;
  end function;
end package body lanes;

library ieee;
use ieee.std_logic_1164.all;
use work.lanes.all;

entity lane_monitor is
  port (data : in lane_array(0 to 3); active : out boolean);
end entity lane_monitor;

architecture rtl of lane_monitor is
begin
  active <= any_lane_active(data);
end architecture rtl;
