library ieee;
use ieee.std_logic_1164.all;

entity pulse_stretch is
  generic (CYCLES : positive := 3);
  port (clk, pulse : in std_ulogic; stretched : out std_ulogic);
end entity pulse_stretch;

architecture rtl of pulse_stretch is
  signal left : natural range 0 to CYCLES := 0;
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if pulse = '1' then
        left <= CYCLES;
      elsif left > 0 then
        left <= left - 1;
      end if;
    end if;
  end process;
  stretched <= '1' when left > 0 else '0';
end architecture rtl;
