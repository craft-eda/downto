library ieee;
use ieee.std_logic_1164.all;

entity parity_gen is
  port (
    data   : in  std_ulogic_vector(15 downto 0);
    parity : out std_ulogic
  );
end entity parity_gen;

architecture rtl of parity_gen is
begin
  parity <= xor data;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity byte_lane is
  port (
    byte_in : in  std_ulogic_vector(7 downto 0);
    p       : out std_ulogic
  );
end entity byte_lane;

architecture rtl of byte_lane is
  signal padded : std_ulogic_vector(15 downto 0);
begin
  padded <= x"00" & byte_in;
  gen : entity work.parity_gen
    port map (data => byte_in, parity => p);
end architecture rtl;
