library ieee;
use ieee.std_logic_1164.all;

entity ping is
  generic (DEPTH : natural := 3);
  port (a : in std_ulogic; y : out std_ulogic);
end entity ping;

library ieee;
use ieee.std_logic_1164.all;

entity pong is
  generic (DEPTH : natural := 3);
  port (a : in std_ulogic; y : out std_ulogic);
end entity pong;

architecture rec of pong is
  signal t : std_ulogic;
begin
  inner : entity work.ping generic map (DEPTH => DEPTH - 1) port map (a => not a, y => t);
  y <= t;
end architecture rec;

architecture rec of ping is
begin
  deeper : if DEPTH >= 0 generate
    p : entity work.pong generic map (DEPTH => DEPTH) port map (a => a, y => y);
  else generate
    y <= a;
  end generate deeper;
end architecture rec;
