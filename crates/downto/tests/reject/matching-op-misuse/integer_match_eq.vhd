library ieee;
use ieee.std_logic_1164.all;

entity burst_counter is
  generic (BURST : positive := 8);
  port (
    clk   : in  std_ulogic;
    valid : in  std_ulogic;
    last  : out std_ulogic
  );
end entity burst_counter;

architecture rtl of burst_counter is
  signal beat : natural range 0 to BURST - 1 := 0;
begin
  count : process (clk) is
  begin
    if rising_edge(clk) and valid = '1' then
      beat <= (beat + 1) mod BURST;
    end if;
  end process count;
  last <= beat ?= BURST - 1;
end architecture rtl;
