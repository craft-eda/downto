library ieee;
use ieee.std_logic_1164.all;

package frame_pkg is
  type byte_array is array (natural range <>) of std_ulogic_vector(7 downto 0);
  procedure find_sync(data : in byte_array; index : out integer);
end package frame_pkg;

package body frame_pkg is
  constant SYNC : std_ulogic_vector(7 downto 0) := x"47";

  procedure find_sync(data : in byte_array; index : out integer) is
  begin
    index := -1;
    for i in data'range loop
      if data(i) = SYNC then
        index := i;
        return i;
      end if;
    end loop;
  end procedure;
end package body frame_pkg;
