library ieee;
use ieee.std_logic_1164.all;

entity thermometer is
  generic (LEVELS : positive := 8);
  port (
    clk   : in  std_ulogic;
    level : in  natural range 0 to LEVELS;
    bar   : out std_ulogic_vector(LEVELS - 1 downto 0)
  );
end entity thermometer;

architecture rtl of thermometer is
begin
  encode : process (clk) is
    function to_bar(n : natural) return std_ulogic_vector;
  begin
    if rising_edge(clk) then
      bar <= to_bar(level);
    end if;
  end process encode;

  assert LEVELS <= 64 report "bar graph too wide" severity failure;

  monitor : process (clk) is
  begin
    if rising_edge(clk) then
      assert level <= LEVELS severity error;
    end if;
  end process monitor;
end architecture rtl;
