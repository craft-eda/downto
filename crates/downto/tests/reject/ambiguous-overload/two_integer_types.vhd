package widths is
  type byte_count is range 0 to 255;
  type word_count is range 0 to 65535;

  function to_bits(n : byte_count) return natural;
  function to_bits(n : word_count) return natural;
end package widths;

package body widths is
  function to_bits(n : byte_count) return natural is
  begin
    return 8 * natural(n);
  end function;

  function to_bits(n : word_count) return natural is
  begin
    return 16 * natural(n);
  end function;
end package body widths;

use work.widths.all;

entity dma_sizing is
  generic (BURST : natural := 4);
end entity dma_sizing;

architecture rtl of dma_sizing is
  constant BITS : natural := to_bits(16);
  signal buffer_bits : bit_vector(BITS - 1 downto 0);
begin
end architecture rtl;
