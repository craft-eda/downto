library ieee;
use ieee.std_logic_1164.all;

entity parity_unit is
  generic (WIDTH : positive := 8);
  port (
    data  : in  std_ulogic_vector(WIDTH - 1 downto 0);
    odd   : in  std_ulogic;
    check : out std_ulogic
  );
end entity parity_unit;

architecture rtl of parity_unit is
begin
  calc : block is
    port (
      bits : in  std_ulogic_vector(WIDTH - 1 downto 0);
      mode : in  std_ulogic;
      p    : out std_ulogic
    );
    port map (bits => data, p => check);
  begin
    p <= xor bits xor mode;
  end block calc;

  monitor : process (data) is
  begin
    assert data'length = WIDTH severity failure;
  end process monitor;
end architecture rtl;
