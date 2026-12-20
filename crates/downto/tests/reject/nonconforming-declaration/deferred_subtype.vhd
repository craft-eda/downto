library ieee;
use ieee.std_logic_1164.all;

package build_info is
  constant REVISION  : natural;
  constant FEATURES  : std_ulogic_vector(7 downto 0);
  function describe return string;
end package build_info;

package body build_info is
  constant REVISION : integer := 17;
  constant FEATURES : std_ulogic_vector(7 downto 0) := "00100101";

  function describe return string is
  begin
    return "rev " & natural'image(REVISION);
  end function;
end package body build_info;

library ieee;
use ieee.std_logic_1164.all;
use work.build_info.all;

entity info_rom is
  port (
    sel  : in  std_ulogic;
    data : out std_ulogic_vector(7 downto 0)
  );
end entity info_rom;

architecture rtl of info_rom is
begin
  data <= FEATURES when sel = '1' else std_ulogic_vector'(x"11");
end architecture rtl;
