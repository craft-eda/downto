-- Checks stream_fifo against reference queues from three instances of the
-- generic queue package: beats in flight, packet lengths, and a bounded
-- history of the words seen at the output.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library verif_lib;
use verif_lib.queue_types.all;

entity queue_tb is
  generic (
    PACKETS    : positive := 24;
    DEPTH_LOG2 : positive := 3;
    STALL_MOD  : positive := 3
  );
end entity queue_tb;

architecture sim of queue_tb is
  constant USER_BITS : positive := 3;
  constant PERIOD    : time     := 10 ns;

  shared variable expected : verif_lib.beat_queue_pkg.queue_t;
  shared variable lengths  : verif_lib.int_queue_pkg.queue_t;
  shared variable history  : verif_lib.word_queue_pkg.queue_t;

  signal clk     : std_ulogic := '0';
  signal rst     : std_ulogic := '1';
  signal running : boolean    := true;

  signal s_valid, s_ready, s_last : std_ulogic := '0';
  signal m_valid, m_ready, m_last : std_ulogic := '0';
  signal s_data, m_data           : word_t     := (others => '0');
  signal s_user, m_user           : std_ulogic_vector(USER_BITS - 1 downto 0) := (others => '0');
  signal level, stored           : unsigned(DEPTH_LOG2 downto 0);

  signal sent_packets : natural := 0;

  function to_beat (data : word_t; user : std_ulogic_vector; last : std_ulogic) return beat_t is
  begin
    return (data => data, last => last = '1', user => to_integer(unsigned(user)));
  end function to_beat;
begin
  clk <= not clk after PERIOD / 2 when running else '0';
  rst <= '0' after 3 * PERIOD;

  dut : entity work.stream_fifo
    generic map (WIDTH => DATA_WIDTH, USER_BITS => USER_BITS, DEPTH_LOG2 => DEPTH_LOG2)
    port map (
      clk => clk, rst => rst,
      s_valid => s_valid, s_ready => s_ready, s_data => s_data, s_user => s_user,
      s_last => s_last,
      m_valid => m_valid, m_ready => m_ready, m_data => m_data, m_user => m_user,
      m_last => m_last,
      level => level, packets => stored);

  source : process is
    variable length : positive;
    variable word   : natural := 16#1234#;
  begin
    wait until rst = '0';
    wait until rising_edge(clk);
    for p in 0 to PACKETS - 1 loop
      length := 1 + (p * 7) mod 9;
      lengths.push(length);
      for b in 1 to length loop
        word    := (word * 75 + 74) mod 65537 mod 2 ** DATA_WIDTH;
        s_valid <= '1';
        s_data  <= std_ulogic_vector(to_unsigned(word, DATA_WIDTH));
        s_user  <= std_ulogic_vector(to_unsigned(p mod 8, USER_BITS));
        s_last  <= '1' when b = length else '0';
        loop
          wait until rising_edge(clk);
          exit when s_ready = '1';
        end loop;
        expected.push(to_beat(s_data, s_user, s_last));
      end loop;
      sent_packets <= p + 1;
      -- An idle cycle between some packets.
      if p mod 4 = 3 then
        s_valid <= '0';
        wait until rising_edge(clk);
      end if;
    end loop;
    s_valid <= '0';
    wait;
  end process source;

  sink : process is
    variable cycle    : natural := 0;
    variable got      : beat_t;
    variable want     : beat_t;
    variable beats    : natural := 0;
    variable received : natural := 0;
  begin
    wait until rst = '0';
    while received < PACKETS loop
      m_ready <= '0' when cycle mod STALL_MOD = 0 else '1';
      wait until rising_edge(clk);
      cycle := cycle + 1;
      if m_valid = '1' and m_ready = '1' then
        got  := to_beat(m_data, m_user, m_last);
        want := expected.pop;
        assert got = want
          report "beat mismatch: got " & beat_image(got) & " want " & beat_image(want)
          severity failure;
        if history.is_full then
          history.clear;
        end if;
        history.push(got.data);
        beats := beats + 1;
        if got.last then
          assert beats = lengths.peek
            report "packet " & integer'image(received) & " has " & integer'image(beats)
              & " beats, expected " & integer'image(lengths.peek)
            severity failure;
          beats    := 0;
          received := received + 1;
          assert lengths.pop > 0 severity failure;
        end if;
      end if;
    end loop;
    m_ready <= '0';
    assert expected.is_empty report "beats left: " & expected.dump severity failure;
    assert lengths.size = 0 report "lengths left: " & lengths.dump severity failure;
    report "history tail " & history.dump;
    report "queue high water " & integer'image(expected.high_water);
    report "queue_generic: PASS";
    running <= false;
    wait for PERIOD;
    std.env.finish;
  end process sink;

  -- The FIFO never reports more packets than the source has finished.
  packet_bound : assert rst = '1' or to_integer(stored) <= sent_packets + 1
    report "packet count ahead of the source" severity failure;
end architecture sim;
