library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.fifo_pkg.all;

entity fifo_sync_tb is
  generic (DEPTH : positive := 12);
end entity fifo_sync_tb;

architecture sim of fifo_sync_tb is
  constant WIDTH : positive := 2 + clog2(DEPTH);
  type mode_list is array (natural range <>) of read_mode_t;
  constant MODES : mode_list := (STANDARD, FWFT, REGISTERED);

  signal clk : std_ulogic := '0';
  signal rst : std_ulogic := '1';
  signal wr_en, rd_en : std_ulogic := '0';
  signal wr_data : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '0');
begin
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

    check : process (clk) is
      variable expected : natural := 0;
    begin
      if rising_edge(clk) and flags(4) = '1' and MODES(m) /= FWFT then
        assert to_integer(unsigned(rd_data)) = expected mod 2 ** WIDTH
          report read_mode_t'image(MODES(m)) & " read out of order" severity error;
        expected := expected + 1;
      end if;
    end process check;
  end generate instances;

  stimulus : process is
  begin
    wait until rst = '0';
    for burst in 1 to 3 loop
      for i in 1 to DEPTH loop
        wait until falling_edge(clk);
        wr_en <= '1';
        wait until rising_edge(clk);
        wr_data <= std_ulogic_vector(unsigned(wr_data) + 1);
      end loop;
      wr_en <= '0';
      rd_en <= '1';
      for i in 1 to DEPTH loop
        wait until rising_edge(clk);
      end loop;
      rd_en <= '0';
    end loop;
    wait;
  end process stimulus;
end architecture sim;
