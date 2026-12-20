library ieee;
use ieee.std_logic_1164.all;

entity strobe_gen is
  port (
    clk    : in  std_ulogic;
    start  : in  std_ulogic;
    strobe : out std_ulogic
  );
end entity strobe_gen;

architecture behav of strobe_gen is
  procedure pulse(signal s : out std_ulogic) is
  begin
    s <= '1';
    wait for 5 ns;
    s <= '0';
  end procedure;

  procedure mark(signal s : out std_ulogic) is
  begin
    s <= '1', '0' after 5 ns;
  end procedure;
begin
  fire : process (clk) is
  begin
    if rising_edge(clk) and start = '1' then
      pulse(strobe);
    end if;
  end process fire;
end architecture behav;
