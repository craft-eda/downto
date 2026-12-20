library ieee;
use ieee.std_logic_1164.all;

entity blinker is
  generic (
    CLOCK_HZ : positive := 1_000_000;
    RATE_HZ  : positive := 2
  );
  port (
    clk : in  std_ulogic;
    led : out std_ulogic
  );
end entity blinker;

architecture rtl of blinker is
  constant HALF : positive := CLOCK_HZ / RATE_HZ / 2;
  signal count  : natural range 0 to HALF - 1 := 0;
  signal state  : std_ulogic := '0';
begin
  flash : process (clk, RATE_HZ) is
  begin
    if rising_edge(clk) then
      if count = HALF - 1 then
        count <= 0;
        state <= not state;
      else
        count <= count + 1;
      end if;
    end if;
  end process flash;
  led <= state;
end architecture rtl;
