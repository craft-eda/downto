library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity tone_gen is
  generic (STEP : natural := 37; WIDTH : positive := 12);
  port (
    clk   : in  std_ulogic;
    phase : out unsigned(WIDTH - 1 downto 0)
  );
end entity tone_gen;

architecture rtl of tone_gen is
  constant INCREMENT : unsigned(WIDTH - 1 downto 0) := unsigned(STEP);
  signal acc : unsigned(WIDTH - 1 downto 0) := (others => '0');
begin
  run : process (clk) is
  begin
    if rising_edge(clk) then
      acc <= acc + INCREMENT;
    end if;
  end process run;
  phase <= acc;
end architecture rtl;
