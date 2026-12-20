library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity watchdog is
  generic (TIMEOUT : positive := 1000);
  port (
    clk     : in  std_ulogic;
    kick    : in  std_ulogic;
    expired : out std_ulogic
  );
end entity watchdog;

architecture rtl of watchdog is
  signal remaining : natural range 0 to TIMEOUT := TIMEOUT;
  signal expired   : std_ulogic := '0';
begin
  count : process (clk) is
  begin
    if rising_edge(clk) then
      if kick = '1' then
        remaining <= TIMEOUT;
      elsif remaining > 0 then
        remaining <= remaining - 1;
      end if;
    end if;
  end process count;

  expired <= '1' when remaining = 0 else '0';
end architecture rtl;
