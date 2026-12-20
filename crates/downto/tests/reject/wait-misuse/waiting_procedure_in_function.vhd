library ieee;
use ieee.std_logic_1164.all;

package sensor_model is
  procedure settle;
  function read_temperature(raw : std_ulogic_vector) return integer;
end package sensor_model;

package body sensor_model is
  procedure settle is
  begin
    wait for 1 us;
  end procedure;

  function read_temperature(raw : std_ulogic_vector) return integer is
    variable settle_count : natural := 0;
    variable value        : integer := 0;
  begin
    for i in raw'range loop
      value := value * 2;
      if raw(i) = '1' then
        value := value + 1;
      end if;
    end loop;
    settle;
    return value / 16 - 40 + settle_count;
  end function;
end package body sensor_model;
