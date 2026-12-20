library ieee;
use ieee.std_logic_1164.all;

entity debounce is
  generic (HOLD : positive := 1000);
  port (
    clk    : in  std_ulogic;
    button : in  std_ulogic;
    level  : out std_ulogic
  );
end entity debounce;

architecture rtl of debounce is
  signal stable : std_ulogic := '0';
  signal count  : natural range 0 to HOLD := 0;
begin
  filter : process (clk) is
    variable sample : std_ulogic;
  begin
    if rising_edge(clk) then
      sample := button;
      if sample = stable then
        count <= 0;
      elsif count = HOLD then
        button <= sample;
        count  <= 0;
      else
        count <= count + 1;
      end if;
    end if;
  end process filter;
  level <= stable;
end architecture rtl;
