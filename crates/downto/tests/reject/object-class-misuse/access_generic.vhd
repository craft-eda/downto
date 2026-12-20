package table_pkg is
  type word_array is array (natural range <>) of natural;
  type word_table is access word_array;
end package table_pkg;

use work.table_pkg.all;

entity lookup_rom is
  generic (
    DEPTH : positive := 8;
    INIT  : word_table
  );
  port (
    index : in  natural range 0 to DEPTH - 1;
    data  : out natural
  );
end entity lookup_rom;

architecture rtl of lookup_rom is
begin
  data <= INIT(index);
end architecture rtl;
