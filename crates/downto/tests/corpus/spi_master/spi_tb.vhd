library ieee;
use ieee.std_logic_1164.all;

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
begin
  clk <= not clk after 5 ns;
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

  stimulus : process is
  begin
    wait until rst = '0';
    for i in WORDS'range loop
      tx_data <= WORDS(i);
      start   <= '1';
      wait until rising_edge(clk);
      start   <= '0';
      wait until rising_edge(clk) and busy = '0';
      if i > 0 then
        report "exchanged " & to_hstring(rx_data);
      end if;
    end loop;
    wait;
  end process stimulus;
end architecture sim;
