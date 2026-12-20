package crc16_pkg is
  function crc16_update(crc : bit_vector(15 downto 0); data : bit_vector(7 downto 0))
    return bit_vector;
end package crc16_pkg;

package body crc16_pkg is
  constant POLY : bit_vector(15 downto 0) := x"1021";

  function crc16_update(crc : bit_vector(15 downto 0); data : bit_vector(7 downto 0))
    return bit_vector is
    variable c : bit_vector(15 downto 0) := crc;
  begin
    for i in 7 downto 0 loop
      if (c(15) xor data(i)) = '1' then
        c := (c(14 downto 0) & '0') xor POLY;
      else
        c := c(14 downto 0) & '0';
      end if;
    end loop;
    return c;
  end function;
end package body crc16_pkg;
