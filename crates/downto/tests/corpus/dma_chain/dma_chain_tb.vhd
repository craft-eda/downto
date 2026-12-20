library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_bit_unsigned.all;
use std.env.finish;
use work.dma_pkg.all;

entity dma_chain_tb is
  generic (
    SEGMENTS : positive := 4;
    WIDTH    : positive := 16
  );
end entity dma_chain_tb;

architecture sim of dma_chain_tb is
  constant SLOTS      : positive := SEGMENTS + 2;
  constant DATA_WORDS : positive := 128;
  constant WIN_BITS   : positive := maximum(WIDTH, DESC_BITS);

  -- The chain is built as a linked list before it is written to the DUT.
  type segment;
  type segment_ptr is access segment;
  type segment is record
    slot : natural;
    desc : descriptor;
    next_segment : segment_ptr;
  end record;

  type word_buffer is access bit_vector;

  signal clk      : bit := '0';
  signal rst      : bit := '1';
  signal win_addr : std_ulogic_vector(ADDR_BITS + 1 downto 0) := (others => '0');
  signal win_we   : bit := '0';
  signal win_data : bit_vector(WIN_BITS - 1 downto 0) := (others => '0');
  signal rd_addr  : addr_t := (others => '0');
  signal rd_data  : bit_vector(WIDTH - 1 downto 0);
  signal start    : bit := '0';
  signal head     : addr_t := (others => '0');
  signal hold     : bit := '0';
  signal busy     : bit;
  signal done     : bit;
  signal moved    : natural;
  signal running  : boolean := true;
begin
  clk <= not clk after 5 ns when running;

  dut : entity work.dma_chain
    generic map (SLOTS => SLOTS, DATA_WORDS => DATA_WORDS, WIDTH => WIDTH)
    port map (
      clk => clk, rst => rst, win_addr => win_addr, win_we => win_we, win_data => win_data,
      rd_addr => rd_addr, rd_data => rd_data, start => start, head => head, hold => hold,
      busy => busy, done => done, moved => moved
    );

  stimulus : process is
    variable chain, tail, walk : segment_ptr;
    variable expected          : word_buffer;
    variable total             : natural := 0;
    variable src, dst          : natural;

    procedure write_window(region : std_ulogic_vector(1 downto 0); offset : natural; value : bit_vector) is
    begin
      win_addr <= region & to_stdulogicvector(to_bitvector(offset, ADDR_BITS));
      win_data <= (others => '0');
      win_data(value'length - 1 downto 0) <= value;
      win_we   <= '1';
      wait until clk = '1';
      win_we   <= '0';
    end procedure;

    function pattern(i : natural) return bit_vector is
    begin
      return to_bitvector((i * 37 + 11) mod 2 ** WIDTH, WIDTH);
    end function;
  begin
    wait until clk = '1';
    rst <= '0';

    -- Segment k copies k + 1 words from 4 * k to 64 + 8 * k; slots run backwards.
    for k in 0 to SEGMENTS - 1 loop
      walk := new segment'(
        slot => SLOTS - 1 - k,
        desc => (src => to_bitvector(4 * k, ADDR_BITS), dst => to_bitvector(64 + 8 * k, ADDR_BITS),
                 nxt => (others => '0'), len => to_bitvector(k + 1, LEN_BITS), last => '1'),
        next_segment => null);
      if chain = null then
        chain := walk;
      else
        tail.desc.nxt  := to_bitvector(walk.slot, ADDR_BITS);
        tail.desc.last := '0';
        tail.next_segment := walk;
      end if;
      tail := walk;
      total := total + k + 1;
    end loop;

    for i in 0 to 63 loop
      write_window("00", i, pattern(i));
    end loop;
    walk := chain;
    while walk /= null loop
      write_window("01", walk.slot, pack(walk.desc));
      walk := walk.next_segment;
    end loop;

    expected := new bit_vector(0 to total * WIDTH - 1);
    walk := chain;
    src := 0;
    while walk /= null loop
      for w in 0 to to_integer(walk.desc.len) - 1 loop
        expected(src * WIDTH to (src + 1) * WIDTH - 1) := pattern(to_integer(walk.desc.src) + w);
        src := src + 1;
      end loop;
      walk := walk.next_segment;
    end loop;

    head  <= to_bitvector(chain.slot, ADDR_BITS);
    start <= '1';
    wait until clk = '1' and done = '1';
    start <= '0';
    assert moved = total report "moved " & integer'image(moved) severity failure;

    walk := chain;
    src := 0;
    while walk /= null loop
      dst := to_integer(walk.desc.dst);
      for w in 0 to to_integer(walk.desc.len) - 1 loop
        rd_addr <= to_bitvector(dst + w, ADDR_BITS);
        wait until clk = '1';
        wait until clk = '1';
        assert rd_data = expected(src * WIDTH to (src + 1) * WIDTH - 1)
          report "word " & integer'image(src) & " differs" severity failure;
        src := src + 1;
      end loop;
      tail := walk;
      walk := walk.next_segment;
      deallocate(tail);
    end loop;
    deallocate(expected);
    running <= false;
    finish;
  end process stimulus;
end architecture sim;
