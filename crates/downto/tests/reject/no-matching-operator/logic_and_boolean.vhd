library ieee;
use ieee.std_logic_1164.all;

entity watchdog is
  generic (TIMEOUT : positive := 1000);
  port (
    clk    : in  std_ulogic;
    enable : in  std_ulogic;
    kick   : in  std_ulogic;
    bite   : out std_ulogic
  );
end entity watchdog;

architecture rtl of watchdog is
  signal remaining : natural range 0 to TIMEOUT := TIMEOUT;
begin
  run : process (clk) is
  begin
    if rising_edge(clk) then
      bite <= '0';
      if kick = '1' then
        remaining <= TIMEOUT;
      elsif enable and remaining = 0 then
        bite      <= '1';
        remaining <= TIMEOUT;
      elsif remaining > 0 then
        remaining <= remaining - 1;
      end if;
    end if;
  end process run;
end architecture rtl;
