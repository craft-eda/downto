-- The responding side of a four-phase handshake, written with the wait
-- statement forms: on, until, for, and their combinations.
library ieee;
use ieee.std_logic_1164.all;
use work.handshake_pkg.all;

entity handshake_slave is
  generic (
    TIMING     : timing_t := DEFAULT_TIMING;
    SLOW_EVERY : positive := 5
  );
  port (
    req      : in  std_ulogic;
    data     : in  std_ulogic_vector(7 downto 0);
    ack      : out std_ulogic := '0';
    received : out std_ulogic_vector(7 downto 0) := (others => '0');
    count    : out natural := 0
  );
end entity handshake_slave;

architecture behaviour of handshake_slave is
begin
  respond : process is
    variable n : natural := 0;
  begin
    loop
      -- Phase 1: wait for a request. `wait on` with a condition.
      wait on req until req = '1';
      wait for ack_delay(n, TIMING, SLOW_EVERY);
      received <= data;
      ack      <= '1';
      -- Phase 3: the request falls; give up after a long time.
      wait until req = '0' for 100 * TIMING.timeout;
      assert req = '0' report "handshake_slave: request never released" severity failure;
      wait for TIMING.ack_min;
      ack   <= '0';
      n     := n + 1;
      count <= n;
    end loop;
  end process respond;
end architecture behaviour;
