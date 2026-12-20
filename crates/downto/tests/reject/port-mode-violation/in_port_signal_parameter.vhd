library ieee;
use ieee.std_logic_1164.all;

entity handshake is
  port (
    req : in  std_ulogic;
    ack : in  std_ulogic;
    rdy : out std_ulogic
  );
end entity handshake;

architecture behav of handshake is
  signal ack_int : std_ulogic := '0';

  procedure pulse(signal line : out std_ulogic) is
  begin
    line <= '1', '0' after 10 ns;
  end procedure;
begin
  respond : process is
  begin
    wait until req = '1';
    pulse(ack);
    wait until req = '0';
  end process respond;
  rdy <= ack_int or ack;
end architecture behav;
