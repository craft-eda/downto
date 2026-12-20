library ieee;
use ieee.std_logic_1164.all;
use std.textio.all;

entity stimulus_reader is
  port (
    clk    : in  std_ulogic;
    source : in  text;
    sample : out integer
  );
end entity stimulus_reader;

architecture sim of stimulus_reader is
  file vectors : text open read_mode is "vectors.txt";
begin
  read_next : process (clk) is
    variable l : line;
    variable v : integer;
  begin
    if rising_edge(clk) and not endfile(vectors) then
      readline(vectors, l);
      read(l, v);
      sample <= v;
    end if;
  end process read_next;
end architecture sim;
