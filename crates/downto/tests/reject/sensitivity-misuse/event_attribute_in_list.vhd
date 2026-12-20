library ieee;
use ieee.std_logic_1164.all;

entity ddr_capture is
  port (
    clk  : in  std_ulogic;
    din  : in  std_ulogic;
    rise : out std_ulogic;
    fall : out std_ulogic
  );
end entity ddr_capture;

architecture rtl of ddr_capture is
begin
  capture : process (clk'event) is
  begin
    if rising_edge(clk) then
      rise <= din;
    end if;
    if falling_edge(clk) then
      fall <= din;
    end if;
  end process capture;
end architecture rtl;
