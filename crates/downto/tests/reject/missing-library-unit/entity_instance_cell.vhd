library ieee;
use ieee.std_logic_1164.all;

entity fifo_sync is
  generic (DEPTH : positive := 4);
  port (clk, push, pop : in std_ulogic; empty, full : out std_ulogic);
end entity fifo_sync;

architecture rtl of fifo_sync is
  signal used : natural range 0 to DEPTH := 0;
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if push = '1' and pop = '0' and used < DEPTH then
        used <= used + 1;
      elsif pop = '1' and push = '0' and used > 0 then
        used <= used - 1;
      end if;
    end if;
  end process;
  empty <= '1' when used = 0 else '0';
  full  <= '1' when used = DEPTH else '0';
end architecture rtl;
