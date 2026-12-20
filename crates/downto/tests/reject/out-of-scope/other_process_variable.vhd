library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity rate_meter is
  generic (WINDOW : positive := 1000);
  port (
    clk    : in  std_ulogic;
    event  : in  std_ulogic;
    rate   : out natural range 0 to WINDOW;
    update : out std_ulogic
  );
end entity rate_meter;

architecture rtl of rate_meter is
  signal window_end : std_ulogic := '0';
begin
  timer : process (clk) is
    variable ticks : natural range 0 to WINDOW - 1 := 0;
  begin
    if rising_edge(clk) then
      window_end <= '1' when ticks = WINDOW - 1 else '0';
      ticks := (ticks + 1) mod WINDOW;
    end if;
  end process timer;

  counter : process (clk) is
    variable events : natural range 0 to WINDOW := 0;
  begin
    if rising_edge(clk) then
      update <= window_end;
      if window_end = '1' and ticks = 0 then
        rate   <= events;
        events := 0;
      elsif event = '1' and events < WINDOW then
        events := events + 1;
      end if;
    end if;
  end process counter;
end architecture rtl;
