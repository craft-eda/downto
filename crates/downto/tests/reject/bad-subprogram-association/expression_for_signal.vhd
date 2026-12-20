library ieee;
use ieee.std_logic_1164.all;

entity handshake_tb is
end entity handshake_tb;

architecture sim of handshake_tb is
  signal req, ack, busy : std_ulogic := '0';

  procedure wait_high(signal s : in std_ulogic; timeout : in time) is
  begin
    if s /= '1' then
      wait until s = '1' for timeout;
    end if;
    assert s = '1' report "timed out" severity error;
  end procedure;
begin
  ack <= req after 30 ns;

  stim : process is
  begin
    req <= '1';
    wait_high(ack and not busy, 100 ns);
    req <= '0';
    wait;
  end process stim;
end architecture sim;
