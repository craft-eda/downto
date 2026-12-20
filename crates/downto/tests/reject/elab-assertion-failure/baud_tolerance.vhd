library ieee;
use ieee.std_logic_1164.all;

entity uart_baud is
  generic (
    CLOCK_HZ : positive := 1_000_000;
    BAUD     : positive := 115_200
  );
  port (clk : in std_ulogic; tick : out std_ulogic);
end entity uart_baud;

architecture rtl of uart_baud is
  function divisor(clock, baud : positive) return positive is
    constant div    : positive := clock / baud;
    constant actual : positive := clock / div;
  begin
    assert abs (actual - baud) * 100 <= 2 * baud
      report "baud error above 2 percent" severity failure;
    return div;
  end function;
  constant DIV : positive := divisor(CLOCK_HZ, BAUD);
  signal count : natural range 0 to DIV - 1 := 0;
begin
  count <= 0 when count = DIV - 1 and rising_edge(clk) else count + 1 when rising_edge(clk);
  tick  <= '1' when count = 0 else '0';
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity console is
  port (clk : in std_ulogic; tick : out std_ulogic);
end entity console;

architecture rtl of console is
begin
  baud_gen : entity work.uart_baud
    generic map (CLOCK_HZ => 1_000_000, BAUD => 115_200)
    port map (clk => clk, tick => tick);
end architecture rtl;
