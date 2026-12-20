library ieee;
use ieee.std_logic_1164.all;
use work.crc_pkg.all;

-- Checksums for a byte stream in three common flavours side by side.
entity crc_bank is
  port (
    clk   : in  std_ulogic;
    start : in  std_ulogic;
    valid : in  std_ulogic;
    data  : in  std_ulogic_vector(7 downto 0);
    crc32 : out std_ulogic_vector(31 downto 0);
    crc16 : out std_ulogic_vector(15 downto 0);
    crc8  : out std_ulogic_vector(7 downto 0)
  );
end entity crc_bank;

architecture rtl of crc_bank is
  constant ONES32 : std_ulogic_vector(31 downto 0) := (others => '1');

  -- Catalogue check values over the ASCII string "123456789".
  constant CRC32_OK : boolean :=
    verify(CRC32_POLY, ONES32, ONES32, true, x"CBF43926");
  constant CRC16_OK : boolean :=
    verify(CRC16_POLY, x"FFFF", x"0000", false, x"29B1");
  constant CRC8_OK : boolean :=
    verify(CRC8_POLY, x"00", x"00", false, x"F4");
begin
  assert CRC32_OK and CRC16_OK and CRC8_OK severity failure;

  ethernet : entity work.crc_gen
    generic map (
      POLY => CRC32_POLY, INIT => ONES32, XOROUT => ONES32, REFLECTED => true
    )
    port map (clk => clk, start => start, valid => valid, data => data, crc => crc32);

  ccitt : entity work.crc_gen
    generic map (POLY => CRC16_POLY, INIT => x"FFFF", XOROUT => x"0000")
    port map (clk => clk, start => start, valid => valid, data => data, crc => crc16);

  smbus : entity work.crc_gen
    generic map (POLY => CRC8_POLY, INIT => x"00", XOROUT => x"00", DATA_WIDTH => 8)
    port map (clk, start, valid, data, crc8);
end architecture rtl;
