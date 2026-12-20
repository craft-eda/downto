package timeout_gpkg is
  generic (LIMIT : natural);
  function expired(count : natural) return boolean;
end package timeout_gpkg;

package body timeout_gpkg is
  function expired(count : natural) return boolean is
  begin
    return count >= LIMIT;
  end function;
end package body timeout_gpkg;

package spi_timeout is new work.timeout_gpkg generic map (LIMIT => 2.5);

use work.spi_timeout.all;

entity spi_watchdog is
  port (clk : in bit; busy : in bit; fault : out bit);
end entity spi_watchdog;

architecture rtl of spi_watchdog is
  signal cycles : natural := 0;
begin
  count : process (clk) is
  begin
    if clk'event and clk = '1' then
      cycles <= cycles + 1 when busy = '1' else 0;
    end if;
  end process count;
  fault <= '1' when expired(cycles) else '0';
end architecture rtl;
