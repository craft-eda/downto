library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity bin_counter is
  generic (WIDTH : positive := 8);
  port (
    clk   : in  std_ulogic;
    en    : in  std_ulogic;
    count : out unsigned(WIDTH - 1 downto 0)
  );
end entity bin_counter;

architecture rtl of bin_counter is
  signal value : unsigned(WIDTH - 1 downto 0) := (others => '0');
begin
  step : process (clk) is
  begin
    if rising_edge(clk) and en = '1' then
      value <= value + 1;
    end if;
  end process step;
  count <= value;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity frame_timer is
  port (clk : in std_ulogic; tick : in std_ulogic; frames : out natural);
end entity frame_timer;

architecture rtl of frame_timer is
  signal raw : unsigned(11 downto 0);
begin
  ctr : entity work.bin_counter
    generic map (WIDTH => 12)
    port map (clk => clk, en => tick, count => frames);
  frames <= to_integer(raw);
end architecture rtl;
