library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity addr_incr is
  generic (WIDTH : positive := 12);
  port (
    clk  : in  std_ulogic;
    base : in  std_ulogic_vector(WIDTH - 1 downto 0);
    next_addr : out unsigned(WIDTH - 1 downto 0)
  );
end entity addr_incr;

architecture rtl of addr_incr is
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      next_addr <= unsigned'(base) + 4;
    end if;
  end process step;
end architecture rtl;

-- Word addresses advance by four bytes; the base comes from the
-- descriptor fetched by the DMA engine in the previous cycle.
