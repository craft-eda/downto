library ieee;
use ieee.std_logic_1164.all;

entity enable_mask is
  generic (WIDTH : positive := 8);
  port (
    clk    : in  std_ulogic;
    active : in  natural range 0 to WIDTH;
    d      : in  std_ulogic_vector(WIDTH - 1 downto 0);
    q      : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity enable_mask;

architecture rtl of enable_mask is
begin
  bits : for b in 0 to active - 1 generate
    reg : process (clk) is
    begin
      if rising_edge(clk) then
        q(b) <= d(b);
      end if;
    end process reg;
  end generate bits;
end architecture rtl;
