library ieee;
use ieee.std_logic_1164.all;

entity watchdog is
  generic (TIMEOUT : positive := 1000);
  port (
    clk  : in  std_ulogic;
    kick : in  std_ulogic;
    bite : out std_ulogic
  );
end entity watchdog;

architecture rtl of watchdog is
  signal count : natural range 0 to TIMEOUT := 0;
begin
  run : process (clk) is
  begin
    if rising_edge(clk) then
      if kick = '1' then
        count <= 0;
        return;
      end if;
      if count < TIMEOUT then
        count <= count + 1;
      end if;
    end if;
  end process run;
  bite <= '1' when count = TIMEOUT else '0';
end architecture rtl;
