-- Master side of the four-phase handshake. Every SLOW_EVERY-th transfer the
-- slave answers late and the master's `wait until ... for` times out; the
-- master then waits without a limit. Some words repeat the previous value,
-- which the monitor sees as a transaction without an event. The simulation
-- has no clock and ends by event starvation.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.handshake_pkg.all;

entity wait_tb is
  generic (
    WORDS      : positive := 20;
    SLOW_EVERY : positive := 5;
    SETUP_PS   : positive := 2000
  );
end entity wait_tb;

architecture sim of wait_tb is
  constant TIMING : timing_t := (setup => SETUP_PS * 1 ps, ack_min => 3 ns, ack_max => 9 ns,
                                 timeout => 20 ns);

  signal req, ack : std_ulogic := '0';
  signal data     : std_ulogic_vector(7 downto 0) := (others => '0');
  signal received : std_ulogic_vector(7 downto 0);
  signal count    : natural;
  signal counters : counters_t;
  signal done     : boolean := false;
begin
  slave : entity work.handshake_slave
    generic map (TIMING => TIMING, SLOW_EVERY => SLOW_EVERY)
    port map (req => req, data => data, ack => ack, received => received, count => count);

  monitor : entity work.handshake_monitor
    generic map (TIMING => TIMING)
    port map (req => req, ack => ack, data => data, counters => counters);

  master : process is
    variable word      : unsigned(7 downto 0) := x"5A";
    variable timeouts  : natural := 0;
    variable repeats   : natural := 0;
    variable started   : time;
    variable expect_to : natural := 0;
  begin
    wait for 5 ns;
    for n in 0 to WORDS - 1 loop
      -- Every fourth word repeats the previous value.
      if n mod 4 = 3 then
        repeats := repeats + 1;
      else
        word := word + 37;
      end if;
      data <= std_ulogic_vector(word);
      wait for 2 * TIMING.setup;
      req     <= '1';
      started := now;
      wait until ack = '1' for TIMING.timeout;
      -- Exactly the slow transfers time out.
      assert (ack /= '1') = (n mod SLOW_EVERY = SLOW_EVERY - 1)
        report "transfer " & integer'image(n) & ": timed out " & boolean'image(ack /= '1')
          & ", slave slow " & boolean'image(n mod SLOW_EVERY = SLOW_EVERY - 1)
        severity failure;
      if ack /= '1' then
        timeouts := timeouts + 1;
        assert now - started = TIMING.timeout severity failure;
        -- Keep waiting, now without a time limit.
        wait on ack until ack = '1';
      end if;
      assert received = std_ulogic_vector(word)
        report "slave latched " & to_hstring(received) & ", sent "
          & to_hstring(std_ulogic_vector(word))
        severity failure;
      req <= '0';
      wait until ack = '0' for TIMING.timeout;
      assert ack = '0' report "ack stuck high" severity failure;
      assert ack'last_value = '1' severity failure;
      -- An idle gap; wait on either handshake signal, which must not move.
      wait on req, ack for 3 ns;
      assert req'stable(3 ns) and ack'stable(3 ns) severity failure;
      if n mod SLOW_EVERY = SLOW_EVERY - 1 then
        expect_to := expect_to + 1;
      end if;
    end loop;

    wait for 1 ns;
    assert count = WORDS report "slave count " & integer'image(count) severity failure;
    assert timeouts = expect_to
      report "timeouts " & integer'image(timeouts) & ", expected " & integer'image(expect_to)
      severity failure;
    assert counters.transfers = WORDS severity failure;
    -- A repeated word is an update without an event; the first word is
    -- always an event, and so is every other word.
    assert counters.data_events = WORDS - repeats
      report image(counters) severity failure;
    assert counters.data_updates = WORDS report image(counters) severity failure;
    report image(counters) & " timeouts " & integer'image(timeouts);
    report "wait_forms: PASS";
    done <= true;
    wait for TIMING.timeout;
    std.env.finish;
  end process master;

  watchdog : process is
  begin
    wait until done for 1 ms;
    assert done report "watchdog expired" severity failure;
    wait;
  end process watchdog;
end architecture sim;
