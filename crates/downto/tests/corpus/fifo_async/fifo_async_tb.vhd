library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.gray_pkg.all;

entity fifo_async_tb is
  generic (
    WR_PERIOD : time     := 7 ns;
    RD_PERIOD : time     := 11 ns;
    DEPTH     : positive := 16
  );
end entity fifo_async_tb;

architecture sim of fifo_async_tb is
  constant WIDTH : positive := 12;
  constant COUNT : positive := 4 * DEPTH;
  signal wr_clk, rd_clk : std_ulogic := '0';
  signal wr_rst, rd_rst : std_ulogic := '1';
  signal wr_en, rd_en   : std_ulogic := '0';
  signal full, empty    : std_ulogic;
  signal wr_data, rd_data : std_ulogic_vector(WIDTH - 1 downto 0);
  signal saw_full : boolean := false;

  -- The ith word of the stream.
  function word(i : natural) return std_ulogic_vector is
  begin
    return std_ulogic_vector(to_unsigned(i * 37 mod 2 ** WIDTH, WIDTH));
  end function;
begin
  wr_clk <= not wr_clk after WR_PERIOD / 2;
  rd_clk <= not rd_clk after RD_PERIOD / 2;
  wr_rst <= '0' after 5 * WR_PERIOD;
  rd_rst <= '0' after 5 * RD_PERIOD;

  dut : entity work.fifo_async
    generic map (WIDTH => WIDTH, DEPTH => DEPTH, SYNC_DEPTH => 3)
    port map (
      wr_clk => wr_clk, wr_rst => wr_rst, wr_en => wr_en, wr_data => wr_data, full => full,
      rd_clk => rd_clk, rd_rst => rd_rst, rd_en => rd_en, rd_data => rd_data, empty => empty);

  -- Offers each word until a rising edge accepts it (full low).
  producer : process is
  begin
    wait until wr_rst = '0';
    for i in 0 to COUNT - 1 loop
      wr_data <= word(i);
      wr_en   <= '1';
      loop
        wait until rising_edge(wr_clk);
        saw_full <= saw_full or full = '1';
        exit when full = '0';
      end loop;
    end loop;
    wr_en <= '0';
    wait;
  end process producer;

  -- Waits for the FIFO to fill, then reads in a stop-start pattern and
  -- checks that every word arrives once and in order.
  consumer : process is
    variable received : natural := 0;
    variable beat : natural := 0;
  begin
    wait until rd_rst = '0';
    wait until saw_full for 200 * WR_PERIOD * DEPTH;
    assert saw_full report "the FIFO never filled" severity error;
    while received < COUNT loop
      wait until rising_edge(rd_clk);
      if rd_en = '1' and empty = '0' then
        assert rd_data = word(received)
          report "word " & integer'image(received) & " is " & to_hstring(rd_data)
            & ", expected " & to_hstring(word(received)) severity error;
        received := received + 1;
      end if;
      beat := beat + 1;
      rd_en <= '0' when beat mod 5 = 3 else '1';
    end loop;
    rd_en <= '0';
    for i in 1 to 4 * DEPTH loop
      wait until rising_edge(rd_clk);
      assert empty = '1' report "a word was read twice or invented" severity error;
    end loop;
    report "fifo_async: PASS";
    finish;
  end process consumer;
end architecture sim;
