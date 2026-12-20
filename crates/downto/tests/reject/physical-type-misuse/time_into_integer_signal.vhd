library ieee;
use ieee.std_logic_1164.all;

entity latency_probe is
  port (
    req     : in  std_ulogic;
    ack     : in  std_ulogic;
    latency : out natural
  );
end entity latency_probe;

architecture behav of latency_probe is
begin
  measure : process is
    variable t0 : time;
  begin
    wait until req = '1';
    t0 := now;
    wait until ack = '1';
    latency <= (now - t0 + 3) / 1 ns;
  end process measure;
end architecture behav;
