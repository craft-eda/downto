library ieee;
use ieee.std_logic_1164.all;

entity addr_space is
  port (
    addr  : in  natural;
    valid : out std_ulogic
  );
end entity addr_space;

architecture rtl of addr_space is
  constant ADDR_BITS : natural := 34;
  constant SPACE     : natural := 2 ** ADDR_BITS - 1;
begin
  valid <= '1' when addr <= SPACE else '0';
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity space_top is
end entity space_top;

architecture sim of space_top is
  signal v : std_ulogic;
begin
  u : entity work.addr_space port map (addr => 100, valid => v);
end architecture sim;
