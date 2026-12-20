library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity moving_sum is
  generic (
    TAPS  : positive := 8.0;
    WIDTH : positive := 12
  );
  port (
    clk    : in  std_ulogic;
    sample : in  signed(WIDTH - 1 downto 0);
    sum    : out signed(WIDTH + 3 downto 0)
  );
end entity moving_sum;

architecture rtl of moving_sum is
  type window_t is array (0 to TAPS - 1) of signed(WIDTH - 1 downto 0);
  signal window : window_t := (others => (others => '0'));
begin
  shift : process (clk) is
    variable acc : signed(WIDTH + 3 downto 0);
  begin
    if rising_edge(clk) then
      window <= sample & window(0 to TAPS - 2);
      acc := (others => '0');
      for i in window'range loop
        acc := acc + resize(window(i), acc'length);
      end loop;
      sum <= acc;
    end if;
  end process shift;
end architecture rtl;
