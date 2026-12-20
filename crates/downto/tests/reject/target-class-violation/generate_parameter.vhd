library ieee;
use ieee.std_logic_1164.all;

entity bit_reverse is
  generic (WIDTH : positive := 8);
  port (
    vec : in  std_ulogic_vector(WIDTH - 1 downto 0);
    rev : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity bit_reverse;

architecture rtl of bit_reverse is
begin
  lanes : for i in 0 to WIDTH - 1 generate
    signal tmp : std_ulogic;
  begin
    swap : process (vec) is
    begin
      i := WIDTH - 1 - i;
    end process swap;
    tmp <= vec(i);
  end generate lanes;
end architecture rtl;
