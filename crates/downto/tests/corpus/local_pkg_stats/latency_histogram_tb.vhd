library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;

entity latency_histogram_tb is
  generic (
    BUCKETS    : positive := 6;
    PROBE_SKEW : time     := 3 ns
  );
end entity latency_histogram_tb;

architecture sim of latency_histogram_tb is
  constant ID_BITS : positive := 2;
  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal req, rsp  : std_ulogic := '0';
  signal req_id    : unsigned(ID_BITS - 1 downto 0) := (others => '0');
  signal rsp_id    : unsigned(ID_BITS - 1 downto 0) := (others => '0');
  signal rd_bucket : natural range 0 to BUCKETS - 1 := 0;
  signal rd_count  : natural;
  signal worst     : natural;
  signal running   : boolean := true;
  signal req_probe : std_ulogic;
begin
  clk <= not clk after 5 ns when running;

  -- Request as seen at a skewed probe point; sub-nanosecond glitches are filtered.
  req_probe <= reject 1 ns inertial req after PROBE_SKEW;
  assert not (rising_edge(clk) and req_probe = '1' and rst = '1')
    report "request observed during reset" severity error;

  dut : entity work.latency_histogram
    generic map (ID_BITS => ID_BITS, BUCKETS => BUCKETS, MAX_LATENCY => 100)
    port map (clk, rst, req, req_id, rsp, rsp_id, '0', rd_bucket, rd_count, worst);

  stimulus : process is
    package expectations is
      constant LATENCIES : integer_vector := (1, 3, 5, 9, 40);
      function total return natural;
    end package expectations;

    package body expectations is
      function total return natural is
      begin
        return LATENCIES'length;
      end function;
    end package body expectations;

    variable seen : natural := 0;
  begin
    wait until rising_edge(clk);
    rst <= '0';
    for i in expectations.LATENCIES'range loop
      req    <= '1';
      req_id <= to_unsigned(i mod 4, ID_BITS);
      wait until rising_edge(clk);
      req <= '0';
      for t in 2 to expectations.LATENCIES(i) loop
        wait until rising_edge(clk);
      end loop;
      rsp    <= '1';
      rsp_id <= to_unsigned(i mod 4, ID_BITS);
      wait until rising_edge(clk);
      rsp <= '0';
    end loop;
    wait until rising_edge(clk);
    for b in 0 to BUCKETS - 1 loop
      rd_bucket <= b;
      wait for 1 ns;
      seen := seen + rd_count;
    end loop;
    assert seen = expectations.total
      report "histogram holds " & integer'image(seen) & " samples" severity failure;
    assert worst >= 39 report "worst latency " & integer'image(worst) severity failure;
    running <= false;
    wait for 10 ns + PROBE_SKEW;
    report "local_pkg_stats: PASS";
    finish;
  end process stimulus;
end architecture sim;
