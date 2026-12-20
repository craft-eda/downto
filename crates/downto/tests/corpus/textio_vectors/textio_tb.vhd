-- Generates a vector file for bit_stats with a software model, reads it
-- back and applies every vector to the DUT, then appends a summary to a log
-- file and counts its lines. Files are created relative to the working
-- directory of the simulation.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.textio.all;

library tio_lib;
use tio_lib.vector_io_pkg.all;

use work.bit_stats_pkg.all;

entity textio_tb is
  generic (
    WIDTH   : positive := 16;
    VECTORS : positive := 64
  );
end entity textio_tb;

architecture sim of textio_tb is
  constant PERIOD     : time   := 10 ns;
  constant VECTOR_FILE : string := "textio_vectors_" & integer'image(WIDTH) & ".txt";
  constant LOG_FILE    : string := "textio_vectors.log";
  constant TAGS        : string := "zerosparsdensfull";

  signal clk    : std_ulogic := '0';
  signal word   : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '0');
  signal ones   : unsigned(count_width(WIDTH) - 1 downto 0);
  signal parity : std_ulogic;
  signal lzc    : unsigned(count_width(WIDTH) - 1 downto 0);
  signal tzc    : unsigned(count_width(WIDTH) - 1 downto 0);

  function make_word (n : natural) return std_ulogic_vector is
    variable w : unsigned(WIDTH - 1 downto 0);
  begin
    case n mod 4 is
      when 0      => w := (others => '0');
      when 1      => w := shift_left(to_unsigned(1, WIDTH), n mod WIDTH);
      when 2      =>
        w := resize(to_unsigned(n, WIDTH) * to_unsigned(40503, 16), WIDTH);
        w := w xor rotate_left(w, 5);
      when others => w := not shift_right(not to_unsigned(0, WIDTH), n mod WIDTH);
    end case;
    return std_ulogic_vector(w);
  end function make_word;

  function tag_of (n : natural) return string is
    constant k : natural := (n mod 4) * 4;
  begin
    return TAGS(k + 1 to k + 4);
  end function tag_of;
begin
  clk <= not clk after PERIOD / 2;

  dut : entity work.bit_stats
    generic map (WIDTH => WIDTH)
    port map (clk => clk, word => word, ones => ones, parity => parity, lzc => lzc, tzc => tzc);

  main : process is
    file vec_file : text;
    file log      : text;
    variable st   : file_open_status;
    variable v    : vector_t;
    variable w    : std_ulogic_vector(WIDTH - 1 downto 0);
    variable ok   : boolean;
    variable seen : natural := 0;
    variable lnum : natural := 0;
    variable l    : line;
    variable lines_in_log : natural := 0;
  begin
    -- A file that does not exist cannot be opened for reading.
    file_open(st, vec_file, "textio_vectors_missing.txt", read_mode);
    assert st = name_error
      report "opening a missing file gave " & status_image(st) severity failure;

    -- Write the vectors.
    file_open(st, vec_file, VECTOR_FILE, write_mode);
    assert st = open_ok report "cannot create " & VECTOR_FILE & ": " & status_image(st)
      severity failure;
    write_comment(vec_file, "bit_stats vectors, width " & integer'image(WIDTH));
    write_comment(vec_file, "index word ones parity lzc tzc tag");
    for n in 0 to VECTORS - 1 loop
      w := make_word(n);
      v.index  := n;
      v.word   := (others => '0');
      v.word(WIDTH - 1 downto 0) := w;
      v.ones   := popcount(w);
      v.parity := '1' when v.ones mod 2 = 1 else '0';
      v.lzc    := leading_zeros(w);
      v.tzc    := trailing_zeros(w);
      v.tag    := tag_of(n);
      write_vector(vec_file, v, WIDTH);
      if n mod 16 = 15 then
        write_comment(vec_file, "block " & integer'image(n / 16) & " done");
        -- An empty line between blocks.
        writeline(vec_file, l);
      end if;
    end loop;
    file_close(vec_file);

    -- Read them back and apply them.
    file_open(st, vec_file, VECTOR_FILE, read_mode);
    assert st = open_ok report "cannot reopen " & VECTOR_FILE severity failure;
    loop
      read_vector(vec_file, v, WIDTH, ok, lnum);
      exit when not ok;
      assert v.index = seen
        report "vector " & integer'image(v.index) & " out of order at line " & integer'image(lnum)
        severity failure;
      assert v.tag = tag_of(seen) report "tag " & v.tag & " at line " & integer'image(lnum)
        severity failure;
      word <= v.word(WIDTH - 1 downto 0);
      wait until rising_edge(clk);
      wait until falling_edge(clk);
      assert to_integer(ones) = v.ones
        report "ones " & to_string(ones) & " /= " & integer'image(v.ones) severity failure;
      assert parity = to_stdulogic(v.parity)
        report "parity at vector " & integer'image(seen) severity failure;
      assert to_integer(lzc) = v.lzc and to_integer(tzc) = v.tzc
        report "zero counts at vector " & integer'image(seen) & ": " & to_hstring(word)
        severity failure;
      seen := seen + 1;
    end loop;
    file_close(vec_file);
    assert seen = VECTORS
      report "read " & integer'image(seen) & " of " & integer'image(VECTORS) & " vectors"
      severity failure;

    -- Append a summary line to the log, then count the log's lines.
    file_open(st, log, LOG_FILE, append_mode);
    assert st = open_ok report "cannot append to " & LOG_FILE severity failure;
    write(l, string'("width "));
    write(l, WIDTH);
    write(l, string'(" vectors "));
    write(l, seen);
    write(l, string'(" at "));
    write(l, now, right, 12, ns);
    writeline(log, l);
    file_close(log);
    file_open(log, LOG_FILE, read_mode);
    while not endfile(log) loop
      readline(log, l);
      lines_in_log := lines_in_log + 1;
    end loop;
    file_close(log);
    assert lines_in_log >= 1 report "empty log" severity failure;

    report "textio_vectors: PASS";
    std.env.finish;
  end process main;
end architecture sim;
