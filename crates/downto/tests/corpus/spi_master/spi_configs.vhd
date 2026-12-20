configuration spi_tb_counter of spi_tb is
  for sim
    for controller : spi_master
      use entity work.spi_master(counter)
        generic map (WIDTH => WIDTH, CPOL => CPOL, CPHA => CPHA, CLK_DIV => CLK_DIV, LSB_FIRST => false);
    end for;
  end for;
end configuration spi_tb_counter;

configuration spi_tb_fsm of spi_tb is
  for sim
    for all : spi_master
      use entity work.spi_master(fsm);
    end for;
  end for;
end configuration spi_tb_fsm;

library ieee;
use ieee.std_logic_1164.all;

entity spi_pair is
  port (
    clk, rst, start : in  std_ulogic;
    miso            : in  std_ulogic;
    done            : out std_ulogic
  );
end entity spi_pair;

architecture structural of spi_pair is
  signal busy : std_ulogic_vector(0 to 1);

  component spi_master is
    generic (WIDTH : positive; CPOL, CPHA : bit := '0'; LSB_FIRST : boolean := false);
    port (
      clk, rst, start : in std_ulogic;
      tx_data : in  std_ulogic_vector(WIDTH - 1 downto 0);
      rx_data : out std_ulogic_vector(WIDTH - 1 downto 0);
      busy, sclk, mosi : out std_ulogic;
      miso : in  std_ulogic;
      cs_n : out std_ulogic
    );
  end component spi_master;
begin
  primary : component spi_master
    generic map (WIDTH => 12, CPHA => '1')
    port map (clk => clk, rst => rst, start => start, tx_data => x"ABC", rx_data => open,
              busy => busy(0), sclk => open, mosi => open, miso => miso, cs_n => open);
  secondary : spi_master
    generic map (WIDTH => 24, CPOL => '1', LSB_FIRST => true)
    port map (clk => clk, rst => rst, start => start, tx_data => x"123456", rx_data => open,
              busy => busy(1), sclk => open, mosi => open, miso => miso, cs_n => open);
  done <= nor busy;
end architecture structural;

configuration spi_pair_mixed of spi_pair is
  for structural
    for primary : spi_master use entity work.spi_master(fsm);
    end for;
    for secondary : spi_master
      use entity work.spi_master(counter)
        generic map (WIDTH => WIDTH, CPOL => CPOL, CPHA => CPHA, CLK_DIV => 2, LSB_FIRST => LSB_FIRST);
    end for;
  end for;
end configuration spi_pair_mixed;
