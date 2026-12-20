library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package crc_util is
  function crc8(data : std_ulogic_vector; poly : std_ulogic_vector(7 downto 0)) return std_ulogic_vector;
end package crc_util;

package body crc_util is
  function crc8(data : std_ulogic_vector; poly : std_ulogic_vector(7 downto 0)) return std_ulogic_vector is
    variable acc : std_ulogic_vector(7 downto 0) := (others => '0');
    variable msb : std_ulogic;
  begin
    if data'length = 0 then
      return;
    end if;
    for i in data'range loop
      msb := acc(7) xor data(i);
      acc := acc(6 downto 0) & '0';
      if msb = '1' then
        acc := acc xor poly;
      end if;
    end loop;
    return acc;
  end function;
end package body crc_util;
