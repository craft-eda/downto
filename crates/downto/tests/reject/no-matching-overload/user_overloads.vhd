library ieee;
use ieee.std_logic_1164.all;

package encode_pkg is
  function encode(v : integer) return bit_vector;
  function encode(v : bit) return bit_vector;
end package encode_pkg;

package body encode_pkg is
  function encode(v : integer) return bit_vector is
    variable r : bit_vector(3 downto 0) := (others => '0');
  begin
    for i in r'reverse_range loop
      r(i) := bit'val((v / 2 ** i) mod 2);
    end loop;
    return r;
  end function;

  function encode(v : bit) return bit_vector is
  begin
    return (3 downto 1 => '0') & v;
  end function;
end package body encode_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.encode_pkg.all;

entity flag_encoder is
  port (flag : in std_ulogic; code : out bit_vector(3 downto 0));
end entity flag_encoder;

architecture rtl of flag_encoder is
begin
  code <= encode(flag);
end architecture rtl;
