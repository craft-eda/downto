-- Presses a bouncing button and checks the debouncer and press classifier
-- with monitors built from signal attributes: concurrent procedure calls,
-- postponed processes and assertions, inertial filtering with a reject
-- limit, and a transport-delayed echo.
library ieee;
use ieee.std_logic_1164.all;
use work.monitor_pkg.all;

entity monitor_tb is
  generic (
    STABLE_CYCLES : positive := 4;
    HOLD_CYCLES   : positive := 10;
    PRESSES       : positive := 8
  );
end entity monitor_tb;

architecture sim of monitor_tb is
  constant PERIOD    : time := 10 ns;
  constant MIN_WIDTH : time := 5 ns;
  constant BOUNCE    : time := 2 ns;

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal raw      : std_ulogic := '0';
  signal filtered : std_ulogic;
  signal echo     : std_ulogic;
  signal clean    : std_ulogic;
  signal state    : std_ulogic_vector(3 downto 0);
  signal short_ev : std_ulogic;
  signal long_ev  : std_ulogic;
  signal running  : boolean := true;

  signal raw_late      : std_ulogic;
  signal glitches      : natural := 0;
  signal raw_rises     : natural := 0;
  signal echo_rises    : natural := 0;
  signal clean_rises   : natural := 0;
  signal filtered_rises : natural := 0;
  signal shorts, longs : natural := 0;
begin
  clk <= not clk after PERIOD / 2 when running;

  dut : entity work.button_unit
    generic map (STABLE_CYCLES => STABLE_CYCLES, HOLD_CYCLES => HOLD_CYCLES)
    port map (clk => clk, rst => rst, raw => raw, clean => clean, state => state,
              short_ev => short_ev, long_ev => long_ev);

  -- Inertial delay drops the bounce pulses; transport delay keeps them.
  filtered <= reject 3 ns inertial raw after 4 ns;
  echo     <= transport raw after 7 ns;

  -- Concurrent procedure calls, re-run on every event of their signals.
  raw_late     <= raw'delayed;
  raw_glitch   : count_glitches(raw, raw_late, MIN_WIDTH, glitches);
  raw_count    : count_rises(raw, raw_rises);
  echo_count   : count_rises(echo, echo_rises);
  clean_count  : count_rises(s => clean, n => clean_rises);
  filter_count : count_rises(filtered, filtered_rises);
  short_count  : count_rises(short_ev, shorts);
  long_count   : count_rises(long_ev, longs);
  onehot_check : postponed check_onehot(state, "press state");

  -- Concurrent assertions; the second is evaluated at the end of each time step.
  exclusive : assert not (short_ev = '1' and long_ev = '1')
    report "short and long press at once" severity failure;
  settled : postponed assert rst = '1' or is_onehot(state)
    report "state not one-hot at the end of a time step" severity failure;

  -- The debounced output never changes twice within the debounce window.
  spacing : process (clean) is
  begin
    if clean'event then
      assert clean'delayed'last_event >= STABLE_CYCLES * PERIOD
        report "clean toggled after only " & time'image(clean'delayed'last_event)
        severity failure;
    end if;
  end process spacing;

  -- At the end of each time step the filtered copy is never in a bounce.
  filter_watch : postponed process (filtered) is
  begin
    if filtered'event then
      assert filtered'last_value /= filtered severity failure;
    end if;
  end process filter_watch;

  stimulus : process is
    variable expect_glitches : natural := 0;
    variable expect_long     : natural := 0;
    variable hold            : time;

    -- Bounces `count` times between the levels, then settles at `level`.
    procedure bounce_to (level : std_ulogic; count : natural) is
    begin
      for i in 1 to count loop
        raw <= level;
        wait for BOUNCE;
        raw <= not level;
        wait for BOUNCE;
        -- Both the pulse and the gap that follows end shorter than MIN_WIDTH.
        expect_glitches := expect_glitches + 2;
      end loop;
      raw <= level;
    end procedure bounce_to;
  begin
    wait for 3 * PERIOD;
    rst <= '0';
    wait for 5 * PERIOD;
    for p in 0 to PRESSES - 1 loop
      assert raw'quiet(4 * PERIOD) report "button not quiet before a press" severity failure;
      bounce_to('1', 1 + p mod 3);
      if p mod 2 = 1 then
        hold        := (HOLD_CYCLES + STABLE_CYCLES + 6) * PERIOD;
        expect_long := expect_long + 1;
      else
        hold := (STABLE_CYCLES + 4) * PERIOD;
      end if;
      wait for hold;
      assert raw'last_event >= hold severity failure;
      bounce_to('0', 2);
      wait for (STABLE_CYCLES + 8) * PERIOD;
    end loop;
    wait for 10 * PERIOD;

    assert glitches = expect_glitches
      report "glitches " & integer'image(glitches) & ", expected "
        & integer'image(expect_glitches)
      severity failure;
    assert echo_rises = raw_rises and raw_rises > PRESSES severity failure;
    assert clean_rises = PRESSES and filtered_rises = PRESSES
      report "rises: clean " & integer'image(clean_rises) & " filtered "
        & integer'image(filtered_rises)
      severity failure;
    assert longs = expect_long and shorts = PRESSES - expect_long
      report "short " & integer'image(shorts) & " long " & integer'image(longs)
      severity failure;
    assert state = "0001" severity failure;
    report "glitches " & integer'image(glitches) & " rises " & integer'image(raw_rises);
    report "sig_attr_monitor: PASS";
    running <= false;
    wait for PERIOD + 7 ns;
    std.env.finish;
  end process stimulus;
end architecture sim;
