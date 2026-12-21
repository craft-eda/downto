-- Exercises association: positional, named and mixed actuals; defaults and
-- `open`; conversion functions and type conversions in port maps;
-- individually associated subelements of array and record formals; and
-- signal, variable, constant and file parameters of subprograms.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.textio.all;
use work.assoc_pkg.all;

entity assoc_tb is
  generic (
    BYTES : positive := 24;
    LIMIT : natural  := 255
  );
end entity assoc_tb;

architecture sim of assoc_tb is
  signal clk     : std_ulogic := '0';
  signal rst     : std_ulogic := '1';
  signal valid   : std_ulogic := '0';
  signal running : boolean    := true;

  -- Accumulator A: positional association.
  signal din_a   : byte_t := (others => '0');
  signal sum_a   : unsigned(15 downto 0);
  signal count_a : natural;

  -- Accumulator B: named association with conversions.
  signal int_in  : integer := 0;
  signal sum_int : integer;
  signal count_b : natural;
  signal ovf_b   : std_ulogic;

  -- Byte swapper: element-wise association.
  signal b0, b1     : byte_t := (others => '0');
  signal b23        : byte_array(0 to 1) := (others => (others => '0'));
  signal swapped    : byte_array(0 to 3);
  signal word_slv   : std_ulogic_vector(31 downto 0);
  signal packed     : byte_array(0 to 7) := (others => (others => '0'));

  -- Span checker: record subelements associated separately.
  signal lo_sig, hi_sig : integer := 0;
  signal probe          : integer := 0;
  signal inside         : boolean;
  signal width          : natural;

  signal strobe : std_ulogic := '1';
  signal flag   : std_ulogic := '0';

  procedure expect_in_span (
    signal v     : in integer;
    constant s   : in span_t;
    constant tag : in string := "value") is
  begin
    assert v >= s.lo and v <= s.hi
      report tag & " " & integer'image(v) & " outside " & integer'image(s.lo) & " to "
        & integer'image(s.hi)
      severity failure;
  end procedure expect_in_span;
begin
  clk <= not clk after 5 ns when running;

  acc_a : entity work.byte_accum
    generic map (65535, 1)
    port map (clk, rst, din_a, valid, sum_a, count_a, open);

  acc_b : entity work.byte_accum
    generic map (LIMIT => LIMIT, STEP => open)
    port map (
      clk           => clk,
      rst           => open,
      din           => to_byte(int_in),
      valid         => valid,
      to_int(sum)   => sum_int,
      count         => count_b,
      overflow      => ovf_b);

  swap : entity work.byte_swap
    port map (
      bytes_in(0)       => b0,
      bytes_in(1)       => b1,
      bytes_in(2 to 3)  => b23,
      bytes_out         => swapped,
      to_slv(word_out)  => word_slv);

  span : entity work.span_check
    port map (span.lo => lo_sig, span.hi => hi_sig, value => probe, inside => inside,
              width => width);

  -- Concurrent procedure calls: positional, and named with a default left out.
  expect_in_span(count_b, (0, 1000), "count_b");
  expect_in_span(v => sum_int, s => (lo => 0, hi => LIMIT));

  stimulus : process is
    variable stats  : stats_t := NO_STATS;
    variable hi, lo : byte_t;
    variable data   : byte_array(0 to BYTES - 1);
    variable total  : natural := 0;
  begin
    log_line(output, "assoc_zoo start");
    log_line(f => output, msg => "positional, named and mixed calls", indent => 1);
    wait_cycles(clk, 2);
    rst <= '0';
    wait_cycles(clk => clk);

    for i in data'range loop
      data(i) := to_byte(i * 29 + 3);
    end loop;

    for i in data'range loop
      wait until falling_edge(clk);
      din_a  <= data(i);
      int_in <= to_integer(data(i));
      valid  <= '1';
      accumulate(stats, to_integer(data(i)));
      accumulate(x => 1, stats => stats, weight => 0);
      total := total + to_integer(data(i));
    end loop;
    wait until falling_edge(clk);
    valid <= '0';
    wait_cycles(clk, n => 2);

    assert to_integer(sum_a) = total mod 65536
      report "sum_a " & integer'image(to_integer(sum_a)) severity failure;
    assert count_a = BYTES and count_b = BYTES severity failure;
    assert sum_int = total mod (LIMIT + 1)
      report "sum_int " & integer'image(sum_int) & ", expected "
        & integer'image(total mod (LIMIT + 1))
      severity failure;
    assert (ovf_b = '1') = (total > LIMIT) report "overflow flag" severity failure;
    assert stats.count = 2 * BYTES and stats.total = total severity failure;
    assert stats.peak <= 255 and stats.peak >= 1 severity failure;

    -- Default, positional and named actuals of functions.
    assert checksum(data) = total mod 65536 severity failure;
    assert checksum(data, 10) = (total + 10) mod 65536 severity failure;
    assert checksum(data => data, invert => true) = 65535 - total mod 65536 severity failure;
    assert checksum(data(0 to 1), seed => 1, invert => false)
           = 1 + to_integer(data(0)) + to_integer(data(1))
      severity failure;
    assert clip(300) = 255 and clip(-4) = 0 severity failure;
    assert clip(x => -5, s => (lo => -2, hi => 2)) = -2 severity failure;
    assert clip(7, (0, 5)) = 5 severity failure;
    assert width_of((lo => 3, hi => 10)) = 8 severity failure;

    -- Variable out parameters, named.
    split(x"BEEF", hi => hi, lo => lo);
    assert hi = x"BE" and lo = x"EF" severity failure;
    split(lo => lo, hi => hi, word => x"0102");
    assert hi = 1 and lo = 2 severity failure;

    -- Signal parameters: a slice actual and an inout toggle.
    drive_bytes(packed(2 to 5), (x"11", x"22", x"33", x"44"));
    toggle(flag);
    wait for 1 ns;
    assert packed(3) = x"22" and packed(1) = x"00" and flag = '1' severity failure;
    pulse(strobe, level => '0');
    assert strobe = '0' severity failure;
    wait for 0 ns;
    assert strobe = '1' severity failure;
    pulse(s => strobe, len => 3 ns);

    -- Element-wise port associations.
    b0  <= x"A0";
    b1  <= x"B1";
    b23 <= (x"C2", x"D3");
    wait for 1 ns;
    assert swapped = (x"D3", x"C2", x"B1", x"A0") severity failure;
    assert word_slv = x"D3C2B1A0" report "word " & to_hstring(word_slv) severity failure;

    lo_sig <= 10;
    hi_sig <= 20;
    probe  <= 15;
    wait for 1 ns;
    assert inside and width = 11 severity failure;
    probe <= 21;
    wait for 1 ns;
    assert not inside severity failure;

    log_line(output, msg => "assoc_zoo done", indent => 0);
    report "assoc_zoo: PASS";
    running <= false;
    -- The clock stops after its pending edge.
    wait for 10 ns;
    std.env.finish;
  end process stimulus;
end architecture sim;
