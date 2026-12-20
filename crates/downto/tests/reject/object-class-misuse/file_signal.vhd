library ieee;
use ieee.std_logic_1164.all;
use std.textio.all;

entity bus_logger is
  port (
    clk   : in std_ulogic;
    valid : in std_ulogic;
    addr  : in natural range 0 to 255
  );
end entity bus_logger;

architecture sim of bus_logger is
  signal trace : text;
begin
  record_access : process (clk) is
    variable l : line;
  begin
    if rising_edge(clk) and valid = '1' then
      write(l, string'("access @"));
      write(l, addr);
      write(l, string'(" at "));
      write(l, now);
      writeline(trace, l);
    end if;
  end process record_access;
end architecture sim;
