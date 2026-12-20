library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity frame_counter is
  port (
    clk    : in  std_ulogic;
    sof    : in  std_ulogic;
    frames : in  unsigned(15 downto 0);
    lag    : out unsigned(15 downto 0)
  );
end entity frame_counter;

architecture rtl of frame_counter is
  procedure advance(signal count : inout unsigned) is
  begin
    count <= count + 1;
  end procedure;
  signal local : unsigned(15 downto 0) := (others => '0');
begin
  track : process (clk) is
    variable seen : unsigned(15 downto 0) := (others => '0');
  begin
    if rising_edge(clk) then
      if sof = '1' then
        advance(local);
        advance(frames);
      end if;
      lag <= frames - local;
    end if;
  end process track;
end architecture rtl;
