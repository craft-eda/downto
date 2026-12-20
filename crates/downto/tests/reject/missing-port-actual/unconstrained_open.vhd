library ieee;
use ieee.std_logic_1164.all;

entity bit_reverse is
  port (
    din  : in  std_ulogic_vector;
    dout : out std_ulogic_vector
  );
end entity bit_reverse;

architecture rtl of bit_reverse is
begin
  assert din'length = dout'length report "width mismatch" severity failure;
  swap : process (din) is
    variable tmp : std_ulogic_vector(din'length - 1 downto 0);
  begin
    for i in tmp'range loop
      tmp(i) := din(din'low + tmp'high - i);
    end loop;
    dout <= tmp;
  end process swap;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity fft_index is
  generic (BITS : positive := 10);
  port (
    natural_order  : in  std_ulogic_vector(BITS - 1 downto 0);
    reversed_order : out std_ulogic_vector(BITS - 1 downto 0)
  );
end entity fft_index;

architecture rtl of fft_index is
  signal scratch : std_ulogic_vector(BITS - 1 downto 0);
  signal mirror  : std_ulogic_vector(BITS - 1 downto 0);
begin
  probe : entity work.bit_reverse port map (din => natural_order, dout => open);
  rev : entity work.bit_reverse port map (din => natural_order, dout => scratch);
  reversed_order <= scratch;
end architecture rtl;
