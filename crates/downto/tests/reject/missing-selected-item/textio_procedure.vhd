library ieee;
use ieee.std_logic_1164.all;
use std.textio.all;

entity bus_logger is
  generic (TAG : string := "bus");
  port (
    clk   : in std_ulogic;
    valid : in std_ulogic;
    addr  : in std_ulogic_vector(15 downto 0);
    data  : in std_ulogic_vector(31 downto 0)
  );
end entity bus_logger;

architecture sim of bus_logger is
begin
  log : process (clk) is
    variable l     : line;
    variable beats : natural := 0;
  begin
    if rising_edge(clk) and valid = '1' then
      beats := beats + 1;
      write(l, TAG & " #" & integer'image(beats) & " @");
      std.textio.hwrite(l, to_bitvector(addr));
      write(l, string'(" = "));
      std.textio.writehex(l, to_bitvector(data));
      writeline(output, l);
    end if;
  end process log;
end architecture sim;
