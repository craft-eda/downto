library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package bits_pkg is
  function popcount(v : std_ulogic_vector) return natural;
end package bits_pkg;

package body bits_pkg is
  function popcount(v : std_ulogic_vector) return natural is
    variable acc : unsigned(7 downto 0) := (others => '0');
  begin
    for i in v'range loop
      if v(i) = '1' then
        acc := acc + 1;
      end if;
    end loop;
    return acc;
  end function;
end package body bits_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.bits_pkg.all;

entity weight is
  port (word : in std_ulogic_vector(15 downto 0); ones : out natural range 0 to 16);
end entity weight;

architecture rtl of weight is
begin
  ones <= popcount(word);
end architecture rtl;
