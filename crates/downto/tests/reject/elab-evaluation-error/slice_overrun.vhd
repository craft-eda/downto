library ieee;
use ieee.std_logic_1164.all;

package banner is
  function field(text : string; first, width : positive) return string;
end package banner;

package body banner is
  function field(text : string; first, width : positive) return string is
  begin
    return text(first to first + width - 1);
  end function;
end package body banner;

library ieee;
use ieee.std_logic_1164.all;
use work.banner.all;

entity id_rom is
  generic (
    IDENT : string := "DTO-CORE-0042";
    FIRST : positive := 10;
    WIDTH : positive := 5
  );
  port (sel : in natural range 0 to 7; ch : out character);
end entity id_rom;

architecture rtl of id_rom is
  constant SERIAL : string := field(IDENT, FIRST, WIDTH);
begin
  ch <= SERIAL(SERIAL'low + sel mod SERIAL'length);
end architecture rtl;
