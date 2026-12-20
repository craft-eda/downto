package doc_attrs is
  attribute owner : string;
  attribute revision : natural;
end package doc_attrs;

use work.doc_attrs.all;

entity spi_slave is
  port (
    sclk, cs_n, mosi : in  bit;
    miso             : out bit
  );
  attribute owner of spi_slave : architecture is "platform team";
end entity spi_slave;

architecture rtl of spi_slave is
  signal shift : bit_vector(7 downto 0) := (others => '0');
begin
  capture : process (sclk) is
  begin
    if sclk'event and sclk = '1' and cs_n = '0' then
      shift <= shift(6 downto 0) & mosi;
    end if;
  end process capture;
  miso <= shift(7);
end architecture rtl;
