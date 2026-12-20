library ieee;
use ieee.std_logic_1164.all;

entity dma_ctrl is
  port (clk : in std_ulogic; req : in std_ulogic; ack : out std_ulogic);
end entity dma_ctrl;

library ieee;
use ieee.std_logic_1164.all;

entity dma_arbiter is
  port (clk : in std_ulogic; req : in std_ulogic; ack : out std_ulogic);
end entity dma_arbiter;

library ieee;
use ieee.std_logic_1164.all;

entity dma_channel is
  port (clk : in std_ulogic; req : in std_ulogic; ack : out std_ulogic);
end entity dma_channel;

library ieee;
use ieee.std_logic_1164.all;

architecture rtl of dma_ctrl is
  signal grant : std_ulogic;
begin
  arb : entity work.dma_arbiter port map (clk => clk, req => req, ack => grant);
  ack <= grant;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

architecture rtl of dma_arbiter is
  signal busy : std_ulogic := '0';
  signal done : std_ulogic;
begin
  hold : process (clk) is
  begin
    if rising_edge(clk) then
      busy <= req and not done;
    end if;
  end process hold;
  ch0 : entity work.dma_channel port map (clk => clk, req => busy, ack => done);
  ack <= done;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

architecture rtl of dma_channel is
  signal inner : std_ulogic;
begin
  nested : entity work.dma_ctrl port map (clk => clk, req => req, ack => inner);
  ack <= inner;
end architecture rtl;
