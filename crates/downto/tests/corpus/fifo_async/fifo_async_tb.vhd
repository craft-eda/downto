library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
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

  producer : process is
  begin
    wait until wr_rst = '0';
    for i in 0 to COUNT - 1 loop
      wr_data <= std_ulogic_vector(to_unsigned(i * 37 mod 2 ** WIDTH, WIDTH));
      wr_en   <= '1';
      loop
        wait until rising_edge(wr_clk);
        exit when full = '0';
      end loop;
    end loop;
    wr_en <= '0';
    wait;
  end process producer;

  consumer : process is
    variable received : natural := 0;
  begin
    wait until rd_rst = '0';
    while received < COUNT loop
      wait until rising_edge(rd_clk);
      if rd_en = '1' and empty = '0' then
        received := received + 1;
      end if;
      rd_en <= not empty;
    end loop;
    report "received " & integer'image(received) & " words";
    wait;
  end process consumer;
end architecture sim;
