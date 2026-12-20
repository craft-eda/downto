library ieee;
use ieee.std_logic_1164.all;

entity byte_counter is
  port (
    clk   : in  std_ulogic;
    valid : in  std_ulogic;
    bytes : out natural
  );
end entity byte_counter;

architecture rtl of byte_counter is
  signal total : natural := 0;

  procedure tally(variable count : inout natural) is
  begin
    count := count + 1;
  end procedure;
begin
  count : process (clk) is
    variable seen : natural := 0;
  begin
    if rising_edge(clk) and valid = '1' then
      tally(total);
      total <= seen;
    end if;
  end process count;
  bytes <= total;
end architecture rtl;
