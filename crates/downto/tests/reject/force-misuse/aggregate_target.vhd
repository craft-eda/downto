library ieee;
use ieee.std_logic_1164.all;

entity handshake_tb is
end entity handshake_tb;

architecture sim of handshake_tb is
  signal req, ack : std_ulogic := '0';
  signal busy     : std_ulogic;
begin
  busy <= req and not ack;

  stall : process is
  begin
    wait for 30 ns;
    req <= '1';
    wait for 30 ns;
    (req, ack) <= force std_ulogic_vector'("10");
    wait for 40 ns;
    assert busy = '1' report "handshake not stalled" severity error;
    ack <= release;
    wait;
  end process stall;
end architecture sim;
