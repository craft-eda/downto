library ieee;
use ieee.std_logic_1164.all;
use std.env.finish;

entity spi_tb is
  generic (MODE : natural range 0 to 3 := 0);
end entity spi_tb;

architecture sim of spi_tb is
  constant CPOL_BIT : bit := bit'val(MODE / 2);
  constant CPHA_BIT : bit := bit'val(MODE mod 2);

  component spi_master is
    generic (
      WIDTH   : positive := 8;
      CPOL    : bit      := '0';
      CPHA    : bit      := '0';
      CLK_DIV : positive := 4
    );
    port (
      clk, rst, start : in std_ulogic;
      tx_data : in  std_ulogic_vector(WIDTH - 1 downto 0);
      rx_data : out std_ulogic_vector(WIDTH - 1 downto 0);
      busy, sclk, mosi : out std_ulogic;
      miso : in  std_ulogic;
      cs_n : out std_ulogic
    );
  end component;

  component spi_slave_model is
    generic (WIDTH : positive := 8; RESET_WORD : std_ulogic_vector := x"5A");
    port (sclk, cs_n, mosi : in std_ulogic; miso : out std_ulogic);
  end component;

  for peripheral : spi_slave_model use entity work.spi_slave_model(behaviour);

  type bus_t is record
    sclk, mosi, miso, cs_n : std_logic;
  end record;
  type word_array is array (natural range <>) of std_ulogic_vector(15 downto 0);
  constant WORDS : word_array := (x"C0DE", x"0001", x"8000", x"FFFF");

  signal clk     : std_ulogic := '0';
  signal rst     : std_ulogic := '1';
  signal start   : std_ulogic := '0';
  signal busy    : std_ulogic;
  signal tx_data, rx_data : std_ulogic_vector(15 downto 0);
  signal spi     : bus_t;
  signal running : boolean := true;
  signal sclk_rises : natural := 0;
begin
  clk <= not clk after 5 ns when running;
  rst <= '0' after 30 ns;

  controller : spi_master
    generic map (WIDTH => 16, CPOL => CPOL_BIT, CPHA => CPHA_BIT, CLK_DIV => 6)
    port map (
      clk => clk, rst => rst, start => start, tx_data => tx_data, rx_data => rx_data,
      busy => busy, sclk => spi.sclk, mosi => spi.mosi, miso => spi.miso, cs_n => spi.cs_n);

  peripheral : spi_slave_model
    generic map (WIDTH => 16, RESET_WORD => x"A5A5")
    port map (sclk => spi.sclk, cs_n => spi.cs_n, mosi => spi.mosi, miso => spi.miso);

  spi.miso <= 'H';

  -- Counts the serial clock pulses of each frame, independently of the master.
  pulses : process (spi.sclk, spi.cs_n) is
  begin
    if falling_edge(spi.cs_n) then
      sclk_rises <= 0;
    elsif rising_edge(spi.sclk) and spi.cs_n = '0' then
      sclk_rises <= sclk_rises + 1;
    end if;
  end process pulses;

  -- Outside a frame the serial clock rests at the level CPOL selects.
  idle_level : process (rst, spi.sclk, spi.cs_n) is
  begin
    if rst = '0' and spi.cs_n = '1' then
      assert spi.sclk = to_x01(CPOL_BIT)
        report "serial clock idles at " & std_logic'image(spi.sclk) & " in mode "
               & integer'image(MODE) severity error;
    end if;
  end process idle_level;

  -- The peripheral echoes the previous word it received, starting with its
  -- reset word, so each exchange returns the word sent one exchange earlier.
  stimulus : process is
    variable expected : std_ulogic_vector(15 downto 0) := x"A5A5";
  begin
    wait until rst = '0';
    wait until rising_edge(clk);
    for i in 0 to WORDS'length loop
      tx_data <= WORDS(i) when i < WORDS'length else x"0000";
      start   <= '1';
      wait until rising_edge(clk) and busy = '1' for 1 us;
      assert busy = '1' report "transfer did not start" severity error;
      start   <= '0';
      wait until rising_edge(clk) and busy = '0' for 10 us;
      assert busy = '0' report "transfer did not end" severity error;
      assert spi.cs_n = '1' report "chip select still active" severity error;
      assert sclk_rises = 16
        report "frame " & integer'image(i) & " had " & integer'image(sclk_rises)
               & " clock pulses" severity error;
      assert rx_data = expected
        report "exchange " & integer'image(i) & " received " & to_hstring(rx_data)
               & ", expected " & to_hstring(expected) severity error;
      if i < WORDS'length then
        expected := WORDS(i);
      end if;
      wait until rising_edge(clk);
    end loop;
    report "spi_master: PASS";
    running <= false;
    finish;
  end process stimulus;
end architecture sim;
