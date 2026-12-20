library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity uart_divisor is
  generic (
    CLOCK_HZ : positive := 50_000_000;
    BAUD     : positive := 115_200
  );
  port (
    clk  : in  std_ulogic;
    rst  : in  std_ulogic;
    tick : out std_ulogic
  );
end entity uart_divisor;

architecture rtl of uart_divisor is
  constant DIVISOR : positive := CLOCK_HZ / BAUD;
  signal count     : unsigned(15 downto 0);
begin
  assert DIVISOR < 2 ** 16 report "divisor does not fit" severity failure;

  run : process (clk) is
  begin
    if rising_edge(clk) then
      tick <= '0';
      if rst = '1' or count = 0 then
        count <= DIVISOR - 1;
        tick  <= not rst;
      else
        count <= count - 1;
      end if;
    end if;
  end process run;
end architecture rtl;
