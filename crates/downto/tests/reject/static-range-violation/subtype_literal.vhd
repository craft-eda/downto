library ieee;
use ieee.std_logic_1164.all;

package logic_levels is
  subtype binary is std_ulogic range '0' to '1';
  constant IDLE_LEVEL : binary := 'Z';
end package logic_levels;

library ieee;
use ieee.std_logic_1164.all;
use work.logic_levels.all;

entity line_idle is
  port (
    en  : in  std_ulogic;
    d   : in  std_ulogic;
    q   : out std_ulogic
  );
end entity line_idle;

architecture rtl of line_idle is
begin
  q <= d when en = '1' else IDLE_LEVEL;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity line_top is
end entity line_top;

architecture sim of line_top is
  signal q : std_ulogic;
begin
  u : entity work.line_idle port map (en => '0', d => '0', q => q);
end architecture sim;
