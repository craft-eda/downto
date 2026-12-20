library ieee;
use ieee.std_logic_1164.all;

entity prefix_or is
  generic (LEVEL : natural range 0 to 6 := 3);
  port (
    x : in  std_ulogic_vector(2 ** LEVEL - 1 downto 0);
    y : out std_ulogic_vector(2 ** LEVEL - 1 downto 0)
  );
end entity prefix_or;

architecture rec of prefix_or is
  constant HALF : natural := 2 ** LEVEL / 2;
  signal lo_out, hi_out : std_ulogic_vector(HALF - 1 downto 0);
begin
  shape : case LEVEL generate
    when 0 =>
      y <= x;
    when others =>
      lo : entity work.prefix_or
        generic map (LEVEL => LEVEL + 1)
        port map (x => x(HALF - 1 downto 0), y => lo_out);
      hi : entity work.prefix_or
        generic map (LEVEL => LEVEL - 1)
        port map (x => x(2 * HALF - 1 downto HALF), y => hi_out);
      y(HALF - 1 downto 0) <= lo_out;
      merge : for i in 0 to HALF - 1 generate
        y(HALF + i) <= hi_out(i) or lo_out(HALF - 1);
      end generate merge;
  end generate shape;
end architecture rec;
