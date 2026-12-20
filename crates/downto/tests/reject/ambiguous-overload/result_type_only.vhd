library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package codec_pkg is
  function decode(code : natural) return unsigned;
  function decode(code : natural) return signed;
end package codec_pkg;

package body codec_pkg is
  function decode(code : natural) return unsigned is
  begin
    return to_unsigned(code, 8);
  end function;

  function decode(code : natural) return signed is
  begin
    return to_signed(code - 128, 8);
  end function;
end package body codec_pkg;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.codec_pkg.all;

entity codec_check is
end entity codec_check;

architecture sim of codec_check is
begin
  assert false report "decoded " & to_string(decode(200)) severity note;
end architecture sim;
