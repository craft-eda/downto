library ieee;
use ieee.std_logic_1164.all;

entity popcount is
  generic (WIDTH : positive := 16);
  port (
    vec   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    count : out natural range 0 to WIDTH
  );
end entity popcount;

architecture behav of popcount is
begin
  sum : process (vec) is
    variable ones : natural range 0 to WIDTH;
  begin
    ones := 0;
    for i in vec'range loop
      if vec(i) = '1' then
        i := i + 1;
      end if;
    end loop;
    count <= ones;
  end process sum;
end architecture behav;
