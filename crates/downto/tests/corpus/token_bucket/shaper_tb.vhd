-- Offers more traffic than the configured rate and checks that the output
-- never exceeds the burst plus the rate, that it keeps up with the rate
-- while backlogged, and that every packet is either sent or dropped.
library ieee;
use ieee.std_logic_1164.all;

library shaper_lib;
use shaper_lib.shaper_pkg.all;

entity shaper_tb is
  generic (
    RATE_MBPS    : positive := 100;
    BURST_KIB    : positive := 2;
    PACKETS      : positive := 40;
    INTERARRIVAL : positive := 100;
    DEPTH        : positive := 16);
end entity shaper_tb;

architecture sim of shaper_tb is
  constant PERIOD  : time       := 10 ns;
  constant RATE    : bit_rate   := RATE_MBPS * 1 mbps;
  constant BURST   : byte_count := BURST_KIB * 1 kib;
  constant MAX_LEN : positive   := minimum(1500, BURST / byte);

  signal clk        : std_ulogic := '0';
  signal rst        : std_ulogic := '1';
  signal in_valid   : std_ulogic := '0';
  signal in_len     : natural    := 0;
  signal sent_valid : std_ulogic;
  signal sent_len   : natural;
  signal drops      : natural;
  signal backlog    : natural;
  signal level      : natural;
  signal start_time : time       := 0 ns;
  signal offering   : boolean    := true;
  signal done       : boolean    := false;

  function packet_length (i : natural) return positive is
  begin
    return 64 + (i * 389) mod (MAX_LEN - 63);
  end function packet_length;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : entity shaper_lib.shaper
    generic map (RATE => RATE, BURST => BURST, CLK_PERIOD => PERIOD, DEPTH => DEPTH)
    port map (
      clk => clk, rst => rst, in_valid => in_valid, in_len => in_len,
      sent_valid => sent_valid, sent_len => sent_len, drops => drops,
      backlog => backlog, level => level);

  source : process is
  begin
    report "shaping to " & bit_rate'image(RATE) & " with a burst of " & byte_count'image(BURST);
    wait until falling_edge(clk);
    wait until falling_edge(clk);
    rst <= '0';
    wait until falling_edge(clk);
    assert level = BURST / byte
      report "bucket starts at " & natural'image(level) & " bytes" severity failure;
    start_time <= now;
    for i in 0 to PACKETS - 1 loop
      in_valid <= '1';
      in_len   <= packet_length(i);
      wait until falling_edge(clk);
      in_valid <= '0';
      for gap in 2 to INTERARRIVAL loop
        wait until falling_edge(clk);
      end loop;
    end loop;
    offering <= false;
    wait;
  end process source;

  monitor : process is
    variable total     : natural := 0;
    variable sent      : natural := 0;
    variable last_time : time    := 0 ns;
    variable allowed   : real;
    variable lag       : real;
  begin
    wait until rising_edge(clk) and rst = '0';
    loop
      wait until falling_edge(clk);
      if sent_valid = '1' then
        total     := total + sent_len;
        sent      := sent + 1;
        last_time := now;
        allowed   := allowance(RATE, BURST, now - start_time);
        assert real(total) <= allowed + 1.0
          report "sent " & natural'image(total) & " bytes by " & time'image(now)
                 & ", allowed " & real'image(allowed)
          severity failure;
      end if;
      exit when not offering and backlog = 0 and sent_valid = '0';
    end loop;
    -- Let the last release drain through the queue register.
    wait until falling_edge(clk);
    assert sent + drops = PACKETS
      report natural'image(sent) & " sent and " & natural'image(drops)
             & " dropped of " & natural'image(PACKETS)
      severity failure;
    lag := allowance(RATE, BURST, last_time - start_time) - real(total);
    assert lag <= real(MAX_LEN) + 2.0
      report "shaper lags the rate by " & real'image(lag) & " bytes" severity failure;
    report natural'image(sent) & " packets, " & natural'image(total) & " bytes, "
           & natural'image(drops) & " drops, last at " & time'image(last_time);
    report "token_bucket: PASS";
    done <= true;
    std.env.finish;
  end process monitor;
end architecture sim;
