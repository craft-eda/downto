library ieee;
use ieee.std_logic_1164.all;

entity addr_match is
  generic (
    BASE : natural := 16#40#;
    SIZE : natural := 4
  );
  port (
    addr : in  natural range 0 to 255;
    sel  : out std_ulogic
  );
end entity addr_match;

architecture rtl of addr_match is
begin
  decode : process (addr) is
  begin
    case addr is
      when BASE to BASE + SIZE - 1 => sel <= '1';
      when others => sel <= '0';
    end case;
  end process decode;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity addr_top is
end entity addr_top;

architecture sim of addr_top is
  signal addr : natural range 0 to 255 := 0;
  signal sel  : std_ulogic;
begin
  u : entity work.addr_match port map (addr => addr, sel => sel);
end architecture sim;
