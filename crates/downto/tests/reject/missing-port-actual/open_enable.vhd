library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity prescaler is
  generic (DIV : positive := 10);
  port (
    clk    : in  std_ulogic;
    enable : in  std_ulogic;
    tick   : out std_ulogic
  );
end entity prescaler;

architecture rtl of prescaler is
  signal count : natural range 0 to DIV - 1 := 0;
begin
  divide : process (clk) is
  begin
    if rising_edge(clk) then
      tick <= '0';
      if enable = '1' then
        if count = DIV - 1 then
          count <= 0;
          tick  <= '1';
        else
          count <= count + 1;
        end if;
      end if;
    end if;
  end process divide;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity baud_clock is
  port (clk : in std_ulogic; baud_tick : out std_ulogic);
end entity baud_clock;

architecture rtl of baud_clock is
begin
  pre : entity work.prescaler
    generic map (DIV => 868)
    port map (clk => clk, enable => open, tick => baud_tick);
end architecture rtl;
