library ieee;
use ieee.std_logic_1164.all;

entity version_reg is
  port (
    sel   : in  std_ulogic;
    value : out natural
  );
end entity version_reg;

architecture rtl of version_reg is
  constant MAJOR : natural := natural'value("3");
  constant MINOR : natural := natural'value("1O");
begin
  value <= MAJOR when sel = '1' else MINOR;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity version_top is
end entity version_top;

architecture sim of version_top is
  signal v : natural;
begin
  u : entity work.version_reg port map (sel => '0', value => v);
end architecture sim;
