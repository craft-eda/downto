library ieee;
use ieee.std_logic_1164.all;

entity rate_limiter is
  generic (MAX_TOKENS : positive := 16);
  port (
    clk    : in  std_ulogic;
    refill : in  std_ulogic;
    take   : in  std_ulogic;
    allow  : out std_ulogic
  );
end entity rate_limiter;

architecture rtl of rate_limiter is
  signal tokens : natural range 0 to MAX_TOKENS := MAX_TOKENS;
  alias budget is tokens [return natural];
begin
  bucket : process (clk) is
  begin
    if rising_edge(clk) then
      if refill = '1' and budget < MAX_TOKENS then
        tokens <= tokens + 1;
      elsif take = '1' and budget > 0 then
        tokens <= tokens - 1;
      end if;
    end if;
  end process bucket;
  allow <= '1' when budget > 0 else '0';
end architecture rtl;
