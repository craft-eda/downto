library ieee;
use ieee.std_logic_1164.all;

entity divider_tick is
  generic (DIV : positive := 1000);
  port (clk : in std_ulogic; tick : out std_ulogic; phase : out std_ulogic);
end entity divider_tick;

architecture rtl of divider_tick is
  signal count : natural range 0 to DIV - 1 := 0;
begin
  run : process (clk) is
  begin
    if rising_edge(clk) then
      if count = DIV - 1 then
        count <= 0;
        tick  <= '1';
      else
        count <= count + 1;
        tick  <= '0';
      end if;
    end if;
  end process run;

  phase <= '1' when count(0) = 1 else '0';
end architecture rtl;
