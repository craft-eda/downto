library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.textio.all;
use std.env.all;
use work.stats_pkg.all;

entity stat_unit_tb is
  generic (
    WIDTH   : positive := 12;
    BINS    : positive := 6;
    SAMPLES : positive := 64;
    STIMULUS_FILE : string := "stat_unit_stimulus.txt";
    REPORT_FILE   : string := "stat_unit_report.txt"
  );
end entity stat_unit_tb;

architecture sim of stat_unit_tb is
  constant COUNT_BITS : positive := 10;
  signal clk     : std_ulogic := '0';
  signal clear   : std_ulogic := '1';
  signal valid   : std_ulogic := '0';
  signal sample  : unsigned(WIDTH - 1 downto 0) := (others => '0');
  signal minimum : unsigned(WIDTH - 1 downto 0);
  signal maximum : unsigned(WIDTH - 1 downto 0);
  signal total   : unsigned(WIDTH + COUNT_BITS - 1 downto 0);
  signal counts  : count_array(0 to BINS - 1)(COUNT_BITS - 1 downto 0);
begin
  clk <= not clk after 5 ns;

  dut : entity work.stat_unit
    generic map (WIDTH => WIDTH, BINS => BINS, COUNT_BITS => COUNT_BITS)
    port map (
      clk => clk, clear => clear, valid => valid, sample => sample,
      minimum => minimum, maximum => maximum, total => total, counts => counts
    );

  run : process is
    file stimulus  : text;
    file summary   : text;
    variable l     : line;
    variable value : std_ulogic_vector(4 * ((WIDTH + 3) / 4) - 1 downto 0);
    variable index : integer;
    variable good  : boolean;
    variable status : file_open_status;
    variable sum   : natural := 0;
  begin
    file_open(status, stimulus, STIMULUS_FILE, write_mode);
    assert status = open_ok
      report "cannot create " & STIMULUS_FILE & ": " & file_open_status'image(status)
      severity failure;
    for i in 0 to SAMPLES - 1 loop
      write(l, i);
      write(l, ' ');
      hwrite(l, std_ulogic_vector(to_unsigned((i * 977 + 13) mod 2 ** WIDTH, value'length)));
      writeline(stimulus, l);
    end loop;
    file_close(stimulus);

    file_open(stimulus, STIMULUS_FILE, read_mode);
    wait until rising_edge(clk);
    clear <= '0';
    while not endfile(stimulus) loop
      readline(stimulus, l);
      read(l, index, good);
      next when not good;
      hread(l, value, good);
      assert good report "malformed line " & integer'image(index) severity failure;
      sample <= resize(unsigned(value), WIDTH);
      sum := sum + to_integer(unsigned(value));
      valid <= '1';
      wait until rising_edge(clk);
    end loop;
    valid <= '0';
    file_close(stimulus);
    wait until rising_edge(clk);

    assert to_integer(total) = sum report "total mismatch" severity error;

    file_open(summary, REPORT_FILE, write_mode);
    write(l, string'("samples="));
    write(l, SAMPLES);
    write(l, string'(" bins="));
    write(l, BINS);
    write(l, string'(" at "));
    write(l, now, right, 12, ns);
    writeline(summary, l);
    write_hex(l, "min", minimum);
    write(l, ' ');
    write_hex(l, "max", maximum);
    write(l, ' ');
    write_hex(l, "sum", total);
    writeline(summary, l);
    write(l, string'("histogram"));
    write_counts(l, counts);
    writeline(summary, l);
    write(l, boolean'image(to_integer(total) = sum), left, 8);
    write(l, real(sum) / real(SAMPLES), right, 10, 3);
    writeline(summary, l);
    file_close(summary);
    deallocate(l);
    stop;
  end process run;
end architecture sim;
