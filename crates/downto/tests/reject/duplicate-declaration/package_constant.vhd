package timing_pkg is
  constant CLK_HZ       : positive := 100_000_000;
  constant BAUD         : positive := 115_200;
  constant DIVISOR      : positive := CLK_HZ / BAUD;
  constant DEBOUNCE_MS  : positive := 20;
  constant DEBOUNCE     : positive := CLK_HZ / 1000 * DEBOUNCE_MS;
  constant REFRESH_HZ   : positive := 1_000;
  constant DIVISOR      : positive := CLK_HZ / REFRESH_HZ;
  function cycles(ns : natural) return natural;
end package timing_pkg;

package body timing_pkg is
  function cycles(ns : natural) return natural is
  begin
    return (ns * (CLK_HZ / 1_000_000) + 999) / 1000;
  end function;
end package body timing_pkg;

use work.timing_pkg.all;

entity tick_gen is
  port (clk : in bit; tick : out bit);
end entity tick_gen;

architecture rtl of tick_gen is
  signal count : natural range 0 to DIVISOR - 1 := 0;
begin
  process (clk) is
  begin
    if clk'event and clk = '1' then
      count <= (count + 1) mod DIVISOR;
    end if;
  end process;
  tick <= '1' when count = 0 else '0';
end architecture rtl;
