library ieee;
use ieee.std_logic_1164.all;

entity pulse_stretch is
  generic (HOLD : positive := 12);
  port (
    clk   : in  std_ulogic;
    pulse : in  std_ulogic;
    level : out std_ulogic
  );
end entity pulse_stretch;

architecture rtl of pulse_stretch is
  signal remaining : natural range 0 to HOLD := 0;
begin
  count : process (clk) is
  begin
    if rising_edge(clk) then
      if pulse = '1' then
        remaining <= HOLD;
      elsif remaining then
        remaining <= remaining - 1;
      end if;
    end if;
  end process count;

  level <= '1' when remaining > 0 else '0';
end architecture rtl;
