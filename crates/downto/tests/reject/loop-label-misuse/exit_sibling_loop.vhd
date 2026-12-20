library ieee;
use ieee.std_logic_1164.all;

entity match_finder is
  generic (ENTRIES : positive := 8; WIDTH : positive := 12);
  port (
    key   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    table : in  std_ulogic_vector(ENTRIES * WIDTH - 1 downto 0);
    hit   : out std_ulogic;
    where : out natural range 0 to ENTRIES - 1
  );
end entity match_finder;

architecture rtl of match_finder is
begin
  search : process (all) is
  begin
    hit   <= '0';
    where <= 0;
    clear_scan : for i in 0 to ENTRIES - 1 loop
      null;
    end loop clear_scan;
    match_scan : for i in 0 to ENTRIES - 1 loop
      if table((i + 1) * WIDTH - 1 downto i * WIDTH) = key then
        hit   <= '1';
        where <= i;
        exit clear_scan;
      end if;
    end loop match_scan;
  end process search;
end architecture rtl;
