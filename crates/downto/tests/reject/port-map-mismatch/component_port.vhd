library ieee;
use ieee.std_logic_1164.all;

entity tristate_buf is
  port (en : in std_ulogic; a : in std_ulogic; y : out std_logic);
end entity tristate_buf;

architecture rtl of tristate_buf is
begin
  y <= a when en = '1' else 'Z';
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity shared_line is
  port (en0, en1, d0, d1 : in std_ulogic; line_out : out std_logic);
end entity shared_line;

architecture rtl of shared_line is
  component tristate_buf is
    port (en : in std_ulogic; a : in std_ulogic; y : out std_logic);
  end component tristate_buf;
begin
  drv0 : component tristate_buf port map (en => en0, a => d0, y => line_out);
  drv1 : component tristate_buf port map (en => en1, d => d1, y => line_out);
end architecture rtl;
