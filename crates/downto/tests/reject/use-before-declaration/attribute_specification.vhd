library ieee;
use ieee.std_logic_1164.all;

entity scrubber is
  port (
    clk     : in  std_ulogic;
    err_in  : in  std_ulogic;
    err_cnt : out natural
  );
end entity scrubber;

architecture rtl of scrubber is
  attribute scrub_period : natural;
  signal count : natural := 0;
  constant PERIOD : natural := count'scrub_period;
  attribute scrub_period of count : signal is 1024;
begin
  tally : process (clk) is
  begin
    if rising_edge(clk) and err_in = '1' then
      count <= (count + 1) mod PERIOD;
    end if;
  end process tally;
  err_cnt <= count;
end architecture rtl;
