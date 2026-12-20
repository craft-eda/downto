library ieee;
use ieee.std_logic_1164.all;

entity irq_pulser is
  port (
    clk   : in  std_ulogic;
    event : in  std_ulogic;
    irq   : out std_ulogic
  );
end entity irq_pulser;

architecture behav of irq_pulser is
  procedure pulse(signal s : out std_ulogic) is
  begin
    s <= '1', '0' after 20 ns;
  end procedure;
begin
  raise : process (clk) is
    variable pending : std_ulogic := '0';
  begin
    if rising_edge(clk) then
      pending := event;
      if pending = '1' then
        pulse(pending);
      end if;
    end if;
  end process raise;
end architecture behav;
