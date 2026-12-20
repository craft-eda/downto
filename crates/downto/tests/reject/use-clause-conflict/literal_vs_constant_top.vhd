use work.link_states.all;
use work.link_limits.all;

entity link_monitor is
  port (
    clk      : in  bit;
    trained  : in  bit;
    lost     : in  bit;
    link_up  : out bit;
    attempts : out natural range 0 to RETRIES
  );
end entity link_monitor;

architecture rtl of link_monitor is
  signal state : link_t := work.link_states.DOWN;
  signal tries : natural range 0 to RETRIES := 0;
begin
  process (clk) is
  begin
    if clk'event and clk = '1' then
      if lost = '1' then
        state <= work.link_states.DOWN;
      elsif trained = '1' and tries < RETRIES then
        state <= UP;
        tries <= tries + 1;
      end if;
    end if;
  end process;
  link_up  <= '1' when state = work.link_states.UP else '0';
  attempts <= tries;
end architecture rtl;
