library ieee;
use ieee.std_logic_1164.all;

entity level_meter is
  port (
    clk    : in  std_ulogic;
    sample : in  integer range 0 to 255;
    reset  : in  std_ulogic;
    peak   : out integer range 0 to 255
  );
end entity level_meter;

architecture rtl of level_meter is
  signal held : integer range 0 to 255 := 0;
begin
  track : process (clk) is
  begin
    if rising_edge(clk) and sample > held then
      held <= sample;
    end if;
  end process track;

  held <= 0 when reset = '1';

  peak <= held;
end architecture rtl;
