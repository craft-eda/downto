library ieee;
use ieee.std_logic_1164.all;

entity burst_counter is
  generic (
    COUNT_BITS : positive := BURST_BITS + 4;
    BURST_BITS : positive := 4
  );
  port (
    clk    : in  std_ulogic;
    beat   : in  std_ulogic;
    last   : in  std_ulogic;
    bursts : out natural range 0 to 2 ** COUNT_BITS - 1
  );
end entity burst_counter;

architecture rtl of burst_counter is
  signal total : natural range 0 to 2 ** COUNT_BITS - 1 := 0;
  signal beats : natural range 0 to 2 ** BURST_BITS - 1 := 0;
begin
  process (clk) is
  begin
    if rising_edge(clk) and beat = '1' then
      if last = '1' then
        total <= (total + 1) mod 2 ** COUNT_BITS;
        beats <= 0;
      else
        beats <= (beats + 1) mod 2 ** BURST_BITS;
      end if;
    end if;
  end process;
  bursts <= total;
end architecture rtl;
