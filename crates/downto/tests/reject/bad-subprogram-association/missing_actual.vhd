library ieee;
use ieee.std_logic_1164.all;

package crc_pkg is
  function crc_step(crc : std_ulogic_vector(15 downto 0); data : std_ulogic_vector(7 downto 0);
                    poly : std_ulogic_vector(15 downto 0)) return std_ulogic_vector;
end package crc_pkg;

package body crc_pkg is
  function crc_step(crc : std_ulogic_vector(15 downto 0); data : std_ulogic_vector(7 downto 0);
                    poly : std_ulogic_vector(15 downto 0)) return std_ulogic_vector is
    variable r : std_ulogic_vector(15 downto 0) := crc;
  begin
    for i in data'range loop
      if (r(15) xor data(i)) = '1' then
        r := (r(14 downto 0) & '0') xor poly;
      else
        r := r(14 downto 0) & '0';
      end if;
    end loop;
    return r;
  end function;
end package body crc_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.crc_pkg.all;

entity crc16 is
  port (clk : in std_ulogic; data : in std_ulogic_vector(7 downto 0); crc : buffer std_ulogic_vector(15 downto 0));
end entity crc16;

architecture rtl of crc16 is
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      crc <= crc_step(crc, data);
    end if;
  end process step;
end architecture rtl;
