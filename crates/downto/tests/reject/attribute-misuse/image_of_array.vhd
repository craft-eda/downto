library ieee;
use ieee.std_logic_1164.all;

entity bus_logger is
  port (
    clk   : in std_ulogic;
    valid : in std_ulogic;
    data  : in std_ulogic_vector(15 downto 0)
  );
end entity bus_logger;

architecture sim of bus_logger is
begin
  log : process (clk) is
  begin
    if rising_edge(clk) and valid = '1' then
      report "beat " & std_ulogic_vector'image(data) severity note;
    end if;
  end process log;
end architecture sim;

-- The logger is attached to every bus monitor in the testbench; its output
-- is compared against the golden transcript by the regression script.
