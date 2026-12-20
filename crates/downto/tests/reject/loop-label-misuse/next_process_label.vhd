library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity ones_counter is
  generic (WIDTH : positive := 32);
  port (
    clk   : in  std_ulogic;
    word  : in  std_ulogic_vector(WIDTH - 1 downto 0);
    mask  : in  std_ulogic_vector(WIDTH - 1 downto 0);
    count : out natural range 0 to WIDTH
  );
end entity ones_counter;

architecture rtl of ones_counter is
begin
  tally : process (clk) is
    variable n : natural range 0 to WIDTH;
  begin
    if rising_edge(clk) then
      n := 0;
      bits : for i in word'range loop
        if mask(i) = '0' then
          next tally;
        end if;
        if word(i) = '1' then
          n := n + 1;
        end if;
      end loop bits;
      count <= n;
    end if;
  end process tally;
end architecture rtl;
