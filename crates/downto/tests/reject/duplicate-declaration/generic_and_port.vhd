library ieee;
use ieee.std_logic_1164.all;

entity clock_divider is
  generic (
    RATIO : positive := 4;
    phase : natural := 0
  );
  port (
    clk_in  : in  std_ulogic;
    rst     : in  std_ulogic;
    clk_out : out std_ulogic;
    phase   : out natural range 0 to RATIO - 1
  );
end entity clock_divider;

architecture rtl of clock_divider is
  signal count : natural range 0 to RATIO - 1 := 0;
begin
  process (clk_in) is
  begin
    if rising_edge(clk_in) then
      if rst = '1' then
        count <= 0;
      else
        count <= (count + 1) mod RATIO;
      end if;
    end if;
  end process;
  clk_out <= '1' when count < RATIO / 2 else '0';
end architecture rtl;
