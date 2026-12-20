context fifo_ctx is
  library ieee;
  use ieee.std_logic_1164.all;
  use work.fifo_defs.all;
end context fifo_ctx;

library work;
context work.fifo_ctx;
use work.fifo_defs.all;

entity fifo_level is
  port (
    clk   : in  std_ulogic;
    push  : in  std_ulogic;
    pop   : in  std_ulogic;
    level : out natural range 0 to DEPTH
  );
end entity fifo_level;

architecture rtl of fifo_level is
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
  level <= used;
end architecture rtl;
