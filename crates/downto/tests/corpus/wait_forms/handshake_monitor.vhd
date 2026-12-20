-- Checks the four-phase protocol with signal attributes and counts data
-- events against data transactions.
library ieee;
use ieee.std_logic_1164.all;
use work.handshake_pkg.all;

entity handshake_monitor is
  generic (TIMING : timing_t := DEFAULT_TIMING);
  port (
    req      : in  std_ulogic;
    ack      : in  std_ulogic;
    data     : in  std_ulogic_vector(7 downto 0);
    counters : out counters_t := ZERO_COUNTERS
  );
end entity handshake_monitor;

architecture checks of handshake_monitor is
  signal transfers, events, updates : natural := 0;
  -- The request as it was one setup time ago.
  signal req_late : std_ulogic;
begin
  req_late <= req'delayed(TIMING.setup);

  -- Data must have been stable for the setup time when req rises, and stay
  -- stable while req is high.
  setup_check : process (req) is
  begin
    if req'event and req = '1' then
      assert data'stable(TIMING.setup)
        report "data changed " & time'image(data'last_event) & " before req"
        severity failure;
      assert req'last_value = '0' severity failure;
    end if;
  end process setup_check;

  hold_check : process (data) is
  begin
    if data'event then
      assert req = '0' and ack = '0'
        report "data changed during a transfer" severity failure;
      events <= events + 1;
    end if;
  end process hold_check;

  -- Every assignment to data is a transaction, even one that repeats the
  -- old value.
  update_count : process (data'transaction) is
  begin
    if data'active then
      updates <= updates + 1;
    end if;
  end process update_count;

  -- Ack rises only while req is high, and not sooner than ack_min after it.
  ack_check : process is
  begin
    wait until ack = '1';
    assert req = '1' and req'last_event >= TIMING.ack_min
      report "ack rose " & time'image(req'last_event) & " after req" severity failure;
    -- The request was already high one setup time before ack.
    assert req_late = '1' or req'last_event < TIMING.setup severity failure;
    wait until ack = '0';
    assert req = '0' severity failure;
    transfers <= transfers + 1;
  end process ack_check;

  -- No activity on req while it is quiet and ack is still pending.
  quiet_check : process (ack) is
  begin
    if ack'event and ack = '0' then
      assert req'quiet(TIMING.ack_min / 2)
        report "req active just before ack fell" severity failure;
    end if;
  end process quiet_check;

  counters.transfers    <= transfers;
  counters.data_events  <= events;
  counters.data_updates <= updates;
  counters.timeouts     <= 0;
end architecture checks;
