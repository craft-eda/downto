library ieee;
use ieee.std_logic_1164.all;

-- Behavioural peripheral that echoes the previous word, mode 0 or 3 only.
entity spi_slave_model is
  generic (WIDTH : positive := 8; RESET_WORD : std_ulogic_vector := x"5A");
  port (
    sclk : in  std_ulogic;
    cs_n : in  std_ulogic;
    mosi : in  std_ulogic;
    miso : out std_ulogic
  );
end entity spi_slave_model;

architecture behaviour of spi_slave_model is
  alias reset_n : std_ulogic_vector(RESET_WORD'length - 1 downto 0) is RESET_WORD;
  signal reply : std_ulogic_vector(WIDTH - 1 downto 0) := reset_n(WIDTH - 1 downto 0);
begin
  process is
    variable incoming : std_ulogic_vector(WIDTH - 1 downto 0);
  begin
    miso <= 'Z';
    wait until cs_n = '0';
    for i in WIDTH - 1 downto 0 loop
      miso <= reply(i);
      wait until rising_edge(sclk) or cs_n = '1';
      exit when cs_n = '1';
      incoming(i) := mosi;
      wait until falling_edge(sclk) or cs_n = '1';
    end loop;
    reply <= incoming;
    -- In mode 3 the frame ends on a rising edge, so chip select may already
    -- be inactive here.
    if cs_n = '0' then
      wait until cs_n = '1';
    end if;
  end process;
end architecture behaviour;
