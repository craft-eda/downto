library ieee;
use ieee.std_logic_1164.all;

entity sync2 is
  port (clk, d : in std_ulogic; q : out std_ulogic);
end entity sync2;

architecture rtl of sync2 is
  signal meta : std_ulogic := '0';
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      meta <= d;
      q <= meta;
    end if;
  end process;
end architecture rtl;
