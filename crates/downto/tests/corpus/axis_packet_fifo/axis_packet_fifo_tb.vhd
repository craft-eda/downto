-- Random packets, some marked corrupt, with random gaps and back-pressure.
-- Every good packet must come out intact and in order; corrupt ones never.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library axis_lib;
use axis_lib.axis_pkg.all;
use work.axis_scoreboard_pkg.all;

entity axis_packet_fifo_tb is
  generic (
    DATA_W   : positive := 32;
    DEPTH    : positive := 32;
    NUM_PACKETS : positive := 60;
    SEED     : positive := 11
  );
end entity axis_packet_fifo_tb;

architecture sim of axis_packet_fifo_tb is
  constant CLK_PERIOD : time := 10 ns;
  constant KEEP_W     : positive := DATA_W / 8;
  subtype stream_beat_t is beat_t(data(DATA_W - 1 downto 0), keep(KEEP_W - 1 downto 0));

  constant IDLE_BEAT : stream_beat_t := (data => (others => '0'), keep => (others => '0'),
                                         last => '0', user => '0');

  shared variable expected : scoreboard_t;
  shared variable rng      : random_t;
  -- The sink draws from its own generator so that the sequence does not
  -- depend on the order in which processes run within a cycle.
  shared variable pressure : random_t;

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal running  : boolean := true;
  signal s_beat   : stream_beat_t := IDLE_BEAT;
  signal s_valid  : std_ulogic := '0';
  signal s_ready  : std_ulogic;
  signal m_beat   : stream_beat_t;
  signal m_valid  : std_ulogic;
  signal m_ready  : std_ulogic := '0';
  signal packets  : natural;
  signal dropped  : natural;
  signal sent_bad : natural := 0;
  signal sent_all : boolean := false;

  function widen(beat : stream_beat_t) return expected_t is
    variable result : expected_t := (data => (others => '0'), keep => (others => '0'), last => '0');
  begin
    result.data(DATA_W - 1 downto 0) := beat.data;
    result.keep(KEEP_W - 1 downto 0) := beat.keep;
    result.last := beat.last;
    return result;
  end function widen;
begin
  clk <= not clk after CLK_PERIOD / 2 when running;
  rst <= '0' after 5 * CLK_PERIOD;

  dut : entity axis_lib.axis_packet_fifo
    generic map (DATA_W => DATA_W, DEPTH => DEPTH)
    port map (clk => clk, rst => rst, s_beat => s_beat, s_valid => s_valid, s_ready => s_ready,
              m_beat => m_beat, m_valid => m_valid, m_ready => m_ready,
              packets => packets, dropped => dropped);

  source : process is
    variable length  : positive;
    variable corrupt : boolean;
    variable beat    : stream_beat_t;
    variable bad     : natural := 0;
    variable top     : natural;
    type pending_t is array (0 to DEPTH - 1) of expected_t;
    variable pending : pending_t;
  begin
    rng.seed(SEED, 3 * SEED + 1);
    wait until rst = '0';
    packet_loop : for p in 1 to NUM_PACKETS loop
      length  := 1 + rng.below(DEPTH / 2);
      corrupt := rng.chance(20);
      for b in 0 to length - 1 loop
        beat.data := rng.bits(DATA_W);
        beat.last := '1' when b = length - 1 else '0';
        beat.keep := (others => '1');
        if beat.last = '1' then
          beat.keep := (others => '0');
          top := rng.below(KEEP_W);
          beat.keep(top downto 0) := (others => '1');
        end if;
        beat.user := '1' when corrupt and beat.last = '1' else '0';
        pending(b) := widen(beat);
        -- Random idle cycles between beats.
        while rng.chance(25) loop
          s_valid <= '0';
          wait until rising_edge(clk);
        end loop;
        s_beat  <= beat;
        s_valid <= '1';
        loop
          wait until rising_edge(clk);
          exit when s_ready = '1';
        end loop;
      end loop;
      s_valid <= '0';
      if corrupt then
        bad := bad + 1;
        next packet_loop;
      end if;
      for b in 0 to length - 1 loop
        expected.push(pending(b));
      end loop;
    end loop packet_loop;
    s_valid  <= '0';
    sent_bad <= bad;
    sent_all <= true;
    wait;
  end process source;

  sink : process is
    variable want  : expected_t;
    variable got   : expected_t;
    variable beats : natural := 0;
  begin
    pressure.seed(SEED + 100, 7);
    wait until rst = '0';
    loop
      m_ready <= '1' when pressure.chance(70) else '0';
      wait until rising_edge(clk);
      if m_valid = '1' and m_ready = '1' then
        assert expected.size > 0 report "unexpected beat " & to_hstring(m_beat.data) severity failure;
        want  := expected.pop;
        got   := widen(m_beat);
        beats := beats + 1;
        assert got = want
          report "beat " & integer'image(beats) & ": data " & to_hstring(got.data)
                 & " keep " & to_string(got.keep) & " last " & std_ulogic'image(got.last)
                 & ", expected " & to_hstring(want.data) & " keep " & to_string(want.keep)
          severity failure;
      end if;
      exit when sent_all and expected.size = 0 and m_valid = '0';
    end loop;
    wait for 4 * CLK_PERIOD;
    assert dropped = sent_bad
      report "dropped " & integer'image(dropped) & " of " & integer'image(sent_bad) severity failure;
    assert packets + dropped = NUM_PACKETS
      report "packet count " & integer'image(packets) severity failure;
    assert beats = expected.pushed
      report "received " & integer'image(beats) & " beats" severity failure;
    report "received " & integer'image(packets) & " packets, " & integer'image(beats) & " beats";
    report "axis_packet_fifo: PASS";
    running <= false;
    std.env.finish;
  end process sink;
end architecture sim;
