library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package checksum_pkg is
  type byte_array is array (natural range <>) of unsigned(7 downto 0);
  function checksum(bytes : byte_array) return unsigned;
end package checksum_pkg;

package body checksum_pkg is
  function checksum(bytes : byte_array) return unsigned is
    variable sum : unsigned;
  begin
    sum := (others => '0');
    for i in bytes'range loop
      sum := sum + bytes(i);
    end loop;
    return sum;
  end function;
end package body checksum_pkg;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.checksum_pkg.all;

entity checksum_check is
end entity checksum_check;

architecture sim of checksum_check is
begin
  assert checksum((x"01", x"02", x"03")) = 6 severity failure;
end architecture sim;
