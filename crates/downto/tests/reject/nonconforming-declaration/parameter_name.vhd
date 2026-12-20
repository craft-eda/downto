library ieee;
use ieee.std_logic_1164.all;

package checksum_pkg is
  subtype byte_t is std_ulogic_vector(7 downto 0);
  function add_byte(total : natural; b : byte_t) return natural;
  function fold(sum : natural) return byte_t;
end package checksum_pkg;

package body checksum_pkg is
  function add_byte(sum : natural; b : byte_t) return natural is
    variable value : natural := 0;
  begin
    for i in b'range loop
      value := value * 2;
      if b(i) = '1' then
        value := value + 1;
      end if;
    end loop;
    return (sum + value) mod 65536;
  end function;

  function fold(sum : natural) return byte_t is
    variable f : natural := sum;
    variable r : byte_t;
  begin
    while f > 255 loop
      f := f mod 256 + f / 256;
    end loop;
    for i in r'reverse_range loop
      r(i) := '1' when f mod 2 = 1 else '0';
      f := f / 2;
    end loop;
    return r;
  end function;
end package body checksum_pkg;
