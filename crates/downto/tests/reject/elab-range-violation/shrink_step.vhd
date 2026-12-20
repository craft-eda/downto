library ieee;
use ieee.std_logic_1164.all;

package shrink_pkg is
  function shrink(n : positive) return natural;
end package shrink_pkg;

package body shrink_pkg is
  function shrink(n : positive) return natural is
  begin
    return n - 2;
  end function;
end package body shrink_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.shrink_pkg.all;

entity reduce_xor is
  generic (N : positive := 6);
  port (
    x : in  std_ulogic_vector(N - 1 downto 0);
    p : out std_ulogic
  );
end entity reduce_xor;

architecture rec of reduce_xor is
  constant M : natural := shrink(N);
  signal partial : std_ulogic;
begin
  base : if N = 1 generate
    p <= x(0);
  else generate
    sub : entity work.reduce_xor
      generic map (N => M)
      port map (x => x(M - 1 downto 0), p => partial);
    p <= partial xor (xor x(N - 1 downto M));
  end generate base;
end architecture rec;
