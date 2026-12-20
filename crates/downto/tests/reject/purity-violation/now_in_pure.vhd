library ieee;
use ieee.std_logic_1164.all;

entity timestamp is
  port (
    clk   : in  std_ulogic;
    event : in  std_ulogic;
    stamp : out natural
  );
end entity timestamp;

architecture behav of timestamp is
  function to_ns(t : time) return natural is
  begin
    return now / 1 ns;
  end function;
begin
  capture : process (clk) is
  begin
    if rising_edge(clk) and event = '1' then
      stamp <= to_ns(now);
    end if;
  end process capture;
end architecture behav;
