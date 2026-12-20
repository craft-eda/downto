library ieee;
use ieee.std_logic_1164.all;

entity handshake_mon is
  port (
    req : in std_ulogic;
    ack : in std_ulogic
  );
end entity handshake_mon;

architecture sim of handshake_mon is
  signal pending : boolean := false;
begin
  track : process (req, ack) is
  begin
    if rising_edge(req) then
      pending <= true;
    elsif rising_edge(ack) then
      pending <= false;
    end if;
  end process track;

  check : process is
  begin
    wait on track;
    assert not (pending and req = '0')
      report "request withdrawn before acknowledge" severity error;
  end process check;
end architecture sim;
