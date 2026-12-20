library ieee;
use ieee.std_logic_1164.all;

entity nibble_swap is
  port (
    din  : in  std_ulogic_vector(7 downto 0);
    dout : out std_ulogic_vector(7 downto 0)
  );
end entity nibble_swap;

architecture rtl of nibble_swap is
begin
  dout <= din(3 downto 0) & din(7 downto 4);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity byte_lane is
  port (
    hi, lo : in  std_ulogic_vector(3 downto 0);
    whole  : in  std_ulogic_vector(7 downto 0);
    swapped : out std_ulogic_vector(7 downto 0)
  );
end entity byte_lane;

architecture rtl of byte_lane is
begin
  swap : entity work.nibble_swap
    port map (din => whole, din(7 downto 4) => hi, din(3 downto 0) => lo, dout => swapped);
end architecture rtl;
