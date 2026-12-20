library ieee;
use ieee.std_logic_1164.all;

entity baud_tick is
  generic (
    CLK_HZ : positive;
    BAUD   : positive
  );
  port (
    clk  : in  std_ulogic;
    rst  : in  std_ulogic;
    tick : out std_ulogic
  );
end entity baud_tick;

architecture rtl of baud_tick is
  constant DIVISOR : positive := CLK_HZ / BAUD;
  signal count : natural range 0 to DIVISOR - 1 := 0;
begin
  divide : process (clk) is
  begin
    if rising_edge(clk) then
      tick <= '0';
      if rst = '1' then
        count <= 0;
      elsif count = DIVISOR - 1 then
        count <= 0;
        tick  <= '1';
      else
        count <= count + 1;
      end if;
    end if;
  end process divide;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity uart_clocking is
  port (clk, rst : in std_ulogic; tx_tick : out std_ulogic);
end entity uart_clocking;

architecture rtl of uart_clocking is
begin
  tx_div : entity work.baud_tick
    generic map (50_000_000)
    port map (clk, rst, tx_tick);
end architecture rtl;
