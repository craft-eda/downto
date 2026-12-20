library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity event_counter is
  generic (
    WIDTH : positive;
    WRAP  : boolean := true
  );
  port (
    clk   : in  std_ulogic;
    rst   : in  std_ulogic;
    event : in  std_ulogic;
    count : out unsigned(WIDTH - 1 downto 0);
    full  : out std_ulogic
  );
end entity event_counter;

architecture rtl of event_counter is
  constant MAX : unsigned(WIDTH - 1 downto 0) := (others => '1');
  signal value : unsigned(WIDTH - 1 downto 0) := (others => '0');
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        value <= (others => '0');
      elsif event = '1' and (WRAP or value /= MAX) then
        value <= value + 1;
      end if;
    end if;
  end process step;
  count <= value;
  full  <= '1' when value = MAX else '0';
end architecture rtl;
