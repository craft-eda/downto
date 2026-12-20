library ieee;
use ieee.std_logic_1164.all;

entity dual_timer is
  port (clk : in std_ulogic; t0, t1 : out std_ulogic);
end entity dual_timer;

architecture rtl of dual_timer is
  signal c0, c1 : natural range 0 to 99 := 0;
begin
  timer0 : process (clk) is
  begin
    if rising_edge(clk) then
      c0 <= (c0 + 1) mod 100;
    end if;
  end process timer0;

  timer1 : process (clk) is
    alias other is clk'event;
  begin
    if rising_edge(clk) then
      c1 <= (c1 + 3) mod 100;
    end if;
  end process timer1;

  t0 <= '1' when c0 = 0 else '0';
  t1 <= '1' when c1 = 0 else '0';
end architecture rtl;
