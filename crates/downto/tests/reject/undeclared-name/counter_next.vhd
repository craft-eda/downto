library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity event_counter is
  generic (WIDTH : positive := 12);
  port (
    clk    : in  std_ulogic;
    rst    : in  std_ulogic;
    enable : in  std_ulogic;
    count  : out unsigned(WIDTH - 1 downto 0);
    wrap   : out std_ulogic
  );
end entity event_counter;

architecture rtl of event_counter is
  signal count_reg  : unsigned(WIDTH - 1 downto 0) := (others => '0');
  signal count_next : unsigned(WIDTH - 1 downto 0);
begin
  count_next <= count_reg + 1 when enable = '1' else count_reg;

  step : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        count_reg <= (others => '0');
      else
        count_reg <= count_nxt;
      end if;
    end if;
  end process step;

  count <= count_reg;
  wrap  <= '1' when count_reg = (count_reg'range => '1') and enable = '1' else '0';
end architecture rtl;
