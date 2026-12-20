library ieee;
use ieee.std_logic_1164.all;

entity parity_unit is
  port (
    data   : in  std_ulogic_vector(7 downto 0);
    parity : out std_ulogic;
    zero   : out std_ulogic
  );
end entity parity_unit;

architecture rtl of parity_unit is
begin
  parity <= xor data;
  zero   <= nor data;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity rx_check is
  port (
    byte_in  : in  std_ulogic_vector(7 downto 0);
    expected : in  std_ulogic;
    error    : out std_ulogic
  );
end entity rx_check;

architecture rtl of rx_check is
  signal computed : std_ulogic;
begin
  check : entity work.parity_unit
    port map (data => byte_in, parity => computed xor expected, zero => open);
  error <= computed xor expected;
end architecture rtl;
