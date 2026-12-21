library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.fifo_pkg.all;

entity fifo_sync_tb is
  generic (DEPTH : positive := 12);
end entity fifo_sync_tb;

architecture sim of fifo_sync_tb is
  constant WIDTH : positive := 2 + clog2(DEPTH);
  type mode_list is array (natural range <>) of read_mode_t;
  constant MODES : mode_list := (STANDARD, FWFT, REGISTERED);

  -- Words the stimulus leaves in the FIFO before reading and writing at once.
  constant HALF : positive := DEPTH / 2 + 1;
  -- Every accepted word is read back: one full load, one load passed
  -- through while reading and writing at once, and the HALF left behind.
  constant TOTAL_READS : positive := 2 * DEPTH + HALF;

  signal clk : std_ulogic := '0';
  signal rst : std_ulogic := '1';
  signal wr_en, rd_en : std_ulogic := '0';
  signal wr_data : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '0');
  signal done : boolean := false;
begin
  assert DEPTH >= 2 report "the stimulus needs a depth of at least 2" severity failure;

  clk <= not clk after 5 ns;
  rst <= '0' after 22 ns;

  instances : for m in MODES'range generate
    signal rd_data : std_ulogic_vector(WIDTH - 1 downto 0);
    signal flags   : std_ulogic_vector(4 downto 0);
    signal level   : unsigned(clog2(DEPTH + 1) - 1 downto 0);
  begin
    dut : entity work.fifo_sync
      generic map (
        WIDTH => WIDTH, DEPTH => DEPTH, MODE => MODES(m),
        AFULL_PCT => 100 - 100 / DEPTH, AEMPTY_PCT => 100 / DEPTH)
      port map (
        clk => clk, rst => rst,
        wr_en => wr_en, wr_data => wr_data,
        rd_en => rd_en, rd_data => rd_data, rd_valid => flags(4),
        full => flags(3), empty => flags(2),
        almost_full => flags(1), almost_empty => flags(0),
        level => level);

    -- A queue model of the FIFO. At each rising edge the outputs still show
    -- the state after the previous edge, so they are checked against the
    -- model before it takes the edge's write and read.
    check : process (clk) is
      type queue_t is array (0 to DEPTH - 1) of std_ulogic_vector(WIDTH - 1 downto 0);
      variable queue : queue_t;
      variable head, count : natural := 0;
      variable pending : boolean := false;
      variable popped : std_ulogic_vector(WIDTH - 1 downto 0);
      variable reads : natural := 0;
      variable writes, takes : boolean;
      variable tail : natural;
      constant NAME : string := read_mode_t'image(MODES(m));
    begin
      if rising_edge(clk) and rst = '0' then
        assert to_integer(level) = count
          report NAME & " level " & integer'image(to_integer(level)) & ", expected "
            & integer'image(count) severity error;
        assert (flags(3) = '1') = (count = DEPTH) report NAME & " full flag wrong" severity error;
        assert (flags(2) = '1') = (count = 0) report NAME & " empty flag wrong" severity error;
        if MODES(m) = FWFT then
          assert (flags(4) = '1') = (count > 0) report NAME & " valid flag wrong" severity error;
          if count > 0 then
            assert rd_data = queue(head) report NAME & " head word wrong" severity error;
          end if;
        else
          assert (flags(4) = '1') = pending report NAME & " valid flag wrong" severity error;
          if pending then
            assert rd_data = popped report NAME & " read word wrong" severity error;
          end if;
        end if;
        writes := wr_en = '1' and count < DEPTH;
        takes := rd_en = '1' and count > 0;
        pending := takes;
        tail := (head + count) mod DEPTH;
        if writes then
          queue(tail) := wr_data;
        end if;
        if takes then
          popped := queue(head);
          head := (head + 1) mod DEPTH;
          reads := reads + 1;
        end if;
        if writes and not takes then
          count := count + 1;
        elsif takes and not writes then
          count := count - 1;
        end if;
      end if;
      if rising_edge(clk) and done then
        assert reads = TOTAL_READS and count = 0
          report NAME & " read " & integer'image(reads) & " words, expected "
            & integer'image(TOTAL_READS) severity error;
      end if;
    end process check;
  end generate instances;

  -- Inputs change on falling edges; every write offers a new word.
  stimulus : process is
    procedure cycle(write, read : std_ulogic) is
    begin
      wait until falling_edge(clk);
      if wr_en = '1' then
        wr_data <= std_ulogic_vector(unsigned(wr_data) + 1);
      end if;
      wr_en <= write;
      rd_en <= read;
    end procedure;
  begin
    wait until rst = '0';
    -- Overfill, then overdrain: the extra writes and reads are refused.
    for i in 1 to DEPTH + 2 loop
      cycle('1', '0');
    end loop;
    for i in 1 to DEPTH + 1 loop
      cycle('0', '1');
    end loop;
    -- Part fill, then read and write in the same cycles, then drain.
    for i in 1 to HALF loop
      cycle('1', '0');
    end loop;
    for i in 1 to DEPTH loop
      cycle('1', '1');
    end loop;
    for i in 1 to HALF + 2 loop
      cycle('0', '1');
    end loop;
    cycle('0', '0');
    cycle('0', '0');
    done <= true;
    wait until rising_edge(clk);
    wait until rising_edge(clk);
    report "fifo_sync: PASS";
    finish;
  end process stimulus;
end architecture sim;
