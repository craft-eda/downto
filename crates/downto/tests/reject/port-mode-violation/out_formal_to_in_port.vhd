library ieee;
use ieee.std_logic_1164.all;

entity sync2 is
  port (
    clk : in  std_ulogic;
    d   : in  std_ulogic;
    q   : out std_ulogic
  );
end entity sync2;

architecture rtl of sync2 is
  signal meta : std_ulogic := '0';
begin
  meta <= d when rising_edge(clk);
  q    <= meta when rising_edge(clk);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity sync_top is
  port (
    clk      : in  std_ulogic;
    async_in : in  std_ulogic;
    ready    : in  std_ulogic;
    level    : out std_ulogic
  );
end entity sync_top;

architecture rtl of sync_top is
  signal synced : std_ulogic;
begin
  stage : entity work.sync2
    port map (clk => clk, d => async_in, q => ready);
  level <= synced and ready;
end architecture rtl;
