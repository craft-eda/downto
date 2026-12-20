library ieee;
use ieee.std_logic_1164.all;

entity lane_swap is
  generic (LANES : positive := 4);
  port (
    clk  : in  std_ulogic;
    din  : in  std_ulogic_vector(LANES - 1 downto 0);
    dout : out std_ulogic_vector(LANES - 1 downto 0)
  );
end entity lane_swap;

architecture rtl of lane_swap is
  signal swapped : std_ulogic_vector(LANES - 1 downto 0);
begin
  swap : for k in 0 to k + LANES - 1 generate
    swapped(k) <= din(LANES - 1 - k);
  end generate swap;

  outreg : process (clk) is
  begin
    if rising_edge(clk) then
      dout <= swapped;
    end if;
  end process outreg;
end architecture rtl;
