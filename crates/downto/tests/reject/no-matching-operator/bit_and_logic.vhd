library ieee;
use ieee.std_logic_1164.all;

entity irq_mask is
  generic (LINES : positive := 8);
  port (
    clk     : in  std_ulogic;
    pending : in  std_ulogic_vector(LINES - 1 downto 0);
    mask    : in  bit_vector(LINES - 1 downto 0);
    irq     : out std_ulogic
  );
end entity irq_mask;

architecture rtl of irq_mask is
  signal active : std_ulogic_vector(LINES - 1 downto 0);
begin
  active <= pending and mask;

  reduce : process (clk) is
  begin
    if rising_edge(clk) then
      irq <= or active;
    end if;
  end process reduce;
end architecture rtl;

-- Mask bits come from a configuration register kept as bit_vector because
-- it is never tristated; the pending lines are std_ulogic from the pins.
