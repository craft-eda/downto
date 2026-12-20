library ieee;
use ieee.std_logic_1164.all;

entity sleep_ctrl is
  generic (AUTO_SLEEP : boolean := true);
  port (
    clk      : in  std_ulogic;
    activity : in  std_ulogic;
    sleep    : out std_ulogic
  );
end entity sleep_ctrl;

architecture rtl of sleep_ctrl is
  signal idle_cycles : natural range 0 to 1023 := 0;
begin
  watch : process (clk) is
  begin
    if rising_edge(clk) then
      if ?? activity then
        idle_cycles <= 0;
      elsif idle_cycles < 1023 then
        idle_cycles <= idle_cycles + 1;
      end if;
      sleep <= '0';
      if ?? AUTO_SLEEP then
        sleep <= '1' when idle_cycles = 1023 else '0';
      end if;
    end if;
  end process watch;
end architecture rtl;
