-- Timing parameters and counters of an asynchronous four-phase handshake.
package handshake_pkg is
  type timing_t is record
    setup    : time;  -- Data stable before req rises.
    ack_min  : time;  -- Earliest ack response after a req edge.
    ack_max  : time;  -- Latest ack response for a well-behaved slave.
    timeout  : time;  -- How long the master waits before it counts a timeout.
  end record timing_t;

  constant DEFAULT_TIMING : timing_t :=
    (setup => 2 ns, ack_min => 3 ns, ack_max => 9 ns, timeout => 20 ns);

  type counters_t is record
    transfers    : natural;
    data_events  : natural;
    data_updates : natural;
    timeouts     : natural;
  end record counters_t;

  constant ZERO_COUNTERS : counters_t := (others => 0);

  function image (c : counters_t) return string;
  -- Latency of the n-th transfer: slow every `slow_every` transfers.
  function ack_delay (n : natural; t : timing_t; slow_every : positive) return time;
end package handshake_pkg;

package body handshake_pkg is
  function image (c : counters_t) return string is
  begin
    return "transfers=" & integer'image(c.transfers)
      & " events=" & integer'image(c.data_events)
      & " updates=" & integer'image(c.data_updates)
      & " timeouts=" & integer'image(c.timeouts);
  end function image;

  function ack_delay (n : natural; t : timing_t; slow_every : positive) return time is
  begin
    if n mod slow_every = slow_every - 1 then
      return t.timeout + t.ack_max;
    end if;
    return t.ack_min + (n mod 4) * (t.ack_max - t.ack_min) / 4;
  end function ack_delay;
end package body handshake_pkg;
