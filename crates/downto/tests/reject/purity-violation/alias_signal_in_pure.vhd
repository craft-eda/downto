library ieee;
use ieee.std_logic_1164.all;

entity alarm_unit is
  generic (LIMIT : natural := 3);
  port (
    clk    : in  std_ulogic;
    faults : in  std_ulogic_vector(7 downto 0);
    alarm  : out std_ulogic
  );
end entity alarm_unit;

architecture rtl of alarm_unit is
  signal status : std_ulogic_vector(3 downto 0) := "0001";
  alias armed : std_ulogic is status(0);

  function over_limit(v : std_ulogic_vector) return boolean is
    variable hits : natural := 0;
  begin
    for i in v'range loop
      if v(i) = '1' and armed = '1' then
        hits := hits + 1;
      end if;
    end loop;
    return hits > LIMIT;
  end function;
begin
  alarm <= '1' when rising_edge(clk) and over_limit(faults) else '0';
end architecture rtl;
