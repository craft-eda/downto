library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity mac8 is
  port (
    clk   : in  std_ulogic;
    clear : in  std_ulogic;
    a, b  : in  signed(7 downto 0);
    sum   : out signed(19 downto 0)
  );
end entity mac8;

architecture rtl of mac8 is
begin
  accumulate : process (clk) is
    variable acc : signed(19 downto 0) := (others => '0');
  begin
    if rising_edge(clk) then
      if clear = '1' then
        acc := (others => '0');
      else
        acc <= acc + a * b;
      end if;
      sum <= acc;
    end if;
  end process accumulate;
end architecture rtl;
