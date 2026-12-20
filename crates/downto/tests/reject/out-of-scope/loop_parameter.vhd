library ieee;
use ieee.std_logic_1164.all;

entity first_set is
  generic (WIDTH : positive := 16);
  port (
    vec   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    index : out natural range 0 to WIDTH - 1;
    found : out std_ulogic
  );
end entity first_set;

architecture rtl of first_set is
begin
  scan : process (all) is
    variable hit : boolean;
  begin
    hit := false;
    search : for i in 0 to WIDTH - 1 loop
      if vec(i) = '1' then
        hit := true;
        exit search;
      end if;
    end loop search;
    if hit then
      index <= i;
      found <= '1';
    else
      index <= 0;
      found <= '0';
    end if;
  end process scan;
end architecture rtl;
