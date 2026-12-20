library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity frame_counter is
  generic (WIDTH : positive := 16);
  port (
    clk   : in  std_ulogic;
    rst   : in  std_ulogic;
    sof   : in  std_ulogic;
    count : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity frame_counter;

architecture rtl of frame_counter is
  signal frames : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '0');
begin
  tally : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        frames <= (others => '0');
      elsif sof = '1' then
        frames <= frames + 1;
      end if;
    end if;
  end process tally;
  count <= frames;
end architecture rtl;
