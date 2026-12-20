library ieee;
use ieee.std_logic_1164.all;

package alarm_cfg is
  signal armed : std_ulogic := '1';
  function over_limit(v : std_ulogic_vector; limit : natural) return boolean;
end package alarm_cfg;

package body alarm_cfg is
  function over_limit(v : std_ulogic_vector; limit : natural) return boolean is
    variable hits : natural := 0;
  begin
    for i in v'range loop
      if v(i) = '1' and armed = '1' then
        hits := hits + 1;
      end if;
    end loop;
    return hits > limit;
  end function;
end package body alarm_cfg;

library ieee;
use ieee.std_logic_1164.all;
use work.alarm_cfg.all;

entity alarm_unit is
  generic (LIMIT : natural := 3);
  port (
    clk    : in  std_ulogic;
    faults : in  std_ulogic_vector(7 downto 0);
    alarm  : out std_ulogic
  );
end entity alarm_unit;

architecture rtl of alarm_unit is
begin
  alarm <= '1' when rising_edge(clk) and over_limit(faults, LIMIT) else '0';
end architecture rtl;
