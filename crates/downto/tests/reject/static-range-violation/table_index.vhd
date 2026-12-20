package crc_tables is
  type nibble_table is array (0 to 15) of natural range 0 to 255;
  constant CRC4_TABLE : nibble_table := (
    16#00#, 16#07#, 16#0E#, 16#09#, 16#1C#, 16#1B#, 16#12#, 16#15#,
    16#38#, 16#3F#, 16#36#, 16#31#, 16#24#, 16#23#, 16#2A#, 16#2D#
  );
  constant SEED_ENTRY : natural := CRC4_TABLE(16);
end package crc_tables;

use work.crc_tables.all;

entity crc_seed is
  port (
    load  : in  bit;
    value : out natural range 0 to 255
  );
end entity crc_seed;

architecture rtl of crc_seed is
begin
  value <= SEED_ENTRY when load = '1' else 0;
end architecture rtl;

entity crc_top is
end entity crc_top;

architecture sim of crc_top is
  signal v : natural range 0 to 255;
begin
  u : entity work.crc_seed port map (load => '1', value => v);
end architecture sim;
