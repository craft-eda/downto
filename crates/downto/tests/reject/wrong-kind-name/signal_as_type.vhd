library ieee;
use ieee.std_logic_1164.all;

entity sample_hold is
  generic (WIDTH : positive := 12);
  port (
    clk    : in  std_ulogic;
    hold   : in  std_ulogic;
    sample : in  std_ulogic_vector(WIDTH - 1 downto 0);
    held   : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity sample_hold;

architecture rtl of sample_hold is
  signal latch_value : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '0');
  signal previous    : latch_value;
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      previous <= latch_value;
      if hold = '0' then
        latch_value <= sample;
      end if;
    end if;
  end process;
  held <= latch_value when hold = '1' else previous;
end architecture rtl;
