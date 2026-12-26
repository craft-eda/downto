library ieee;
context numeric_ctx is
  library ieee;
  use ieee.std_logic_1164.all;
  use ieee.numeric_std.all;
end context numeric_ctx;

context work.numeric_ctx;

entity step_counter is
  port (
    clk   : in  std_ulogic;
    count : out unsigned(7 downto 0)
  );
end entity step_counter;

architecture rtl of step_counter is
  signal value : unsigned(7 downto 0) := (others => '0');
begin
  value <= value + 1 when rising_edge(clk);
  count <= value;
end architecture rtl;
