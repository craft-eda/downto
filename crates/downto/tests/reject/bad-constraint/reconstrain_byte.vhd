library ieee;
use ieee.std_logic_1164.all;

package byte_types is
  subtype byte_t is std_ulogic_vector(7 downto 0);
  type byte_array is array (natural range <>) of byte_t;
end package byte_types;

library ieee;
use ieee.std_logic_1164.all;
use work.byte_types.all;

entity nibble_swap is
  port (
    clk  : in  std_ulogic;
    din  : in  byte_t;
    dout : out byte_t
  );
end entity nibble_swap;

architecture rtl of nibble_swap is
  signal low_half : byte_t(3 downto 0);
begin
  swap : process (clk) is
  begin
    if rising_edge(clk) then
      low_half <= din(3 downto 0);
      dout     <= din(3 downto 0) & din(7 downto 4);
    end if;
  end process swap;
end architecture rtl;
