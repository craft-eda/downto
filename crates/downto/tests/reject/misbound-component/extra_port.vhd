library ieee;
use ieee.std_logic_1164.all;

entity spi_shift is
  generic (BITS : positive := 8);
  port (
    sclk : in  std_ulogic;
    load : in  std_ulogic;
    word : in  std_ulogic_vector(BITS - 1 downto 0);
    miso : in  std_ulogic;
    mosi : out std_ulogic;
    got  : out std_ulogic_vector(BITS - 1 downto 0)
  );
end entity spi_shift;

architecture rtl of spi_shift is
  signal shreg : std_ulogic_vector(BITS - 1 downto 0) := (others => '0');
begin
  shift : process (sclk) is
  begin
    if rising_edge(sclk) then
      if load = '1' then
        shreg <= word;
      else
        shreg <= shreg(BITS - 2 downto 0) & miso;
      end if;
    end if;
  end process shift;
  mosi <= shreg(BITS - 1);
  got  <= shreg;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity flash_if is
  port (
    sclk, load, miso : in  std_ulogic;
    cmd              : in  std_ulogic_vector(7 downto 0);
    mosi, cs_n       : out std_ulogic;
    status           : out std_ulogic_vector(7 downto 0)
  );
end entity flash_if;

architecture rtl of flash_if is
  component spi_shift is
    generic (BITS : positive := 8);
    port (
      sclk : in  std_ulogic;
      load : in  std_ulogic;
      word : in  std_ulogic_vector(BITS - 1 downto 0);
      miso : in  std_ulogic;
      mosi : out std_ulogic;
      cs_n : out std_ulogic;
      got  : out std_ulogic_vector(BITS - 1 downto 0)
    );
  end component spi_shift;
begin
  shifter : component spi_shift
    port map (sclk => sclk, load => load, word => cmd, miso => miso,
              mosi => mosi, cs_n => cs_n, got => status);
end architecture rtl;
