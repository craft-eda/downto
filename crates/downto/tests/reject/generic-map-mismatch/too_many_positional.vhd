library ieee;
use ieee.std_logic_1164.all;

entity clock_div is
  generic (RATIO : positive := 2; DUTY_HIGH : natural := 1);
  port (clk_in : in std_ulogic; clk_out : out std_ulogic);
end entity clock_div;

architecture rtl of clock_div is
  signal count : natural range 0 to RATIO - 1 := 0;
begin
  divide : process (clk_in) is
  begin
    if rising_edge(clk_in) then
      count <= (count + 1) mod RATIO;
    end if;
  end process divide;
  clk_out <= '1' when count < DUTY_HIGH else '0';
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity clock_tree is
  port (ref_clk : in std_ulogic; slow_clk : out std_ulogic);
end entity clock_tree;

architecture rtl of clock_tree is
begin
  div8 : entity work.clock_div
    generic map (8, 4, 2)
    port map (clk_in => ref_clk, clk_out => slow_clk);
end architecture rtl;
