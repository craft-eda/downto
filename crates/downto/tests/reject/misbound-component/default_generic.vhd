library ieee;
use ieee.std_logic_1164.all;

entity sync_fifo is
  generic (
    DEPTH : positive;
    WIDTH : positive := 8
  );
  port (
    clk   : in  std_ulogic;
    push  : in  std_ulogic;
    din   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    level : out natural
  );
end entity sync_fifo;

architecture rtl of sync_fifo is
  signal fill : natural range 0 to DEPTH := 0;
begin
  count : process (clk) is
  begin
    if rising_edge(clk) and push = '1' and fill < DEPTH then
      fill <= fill + 1;
    end if;
  end process count;
  level <= fill;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity tx_path is
  port (clk, push : in std_ulogic; din : in std_ulogic_vector(7 downto 0); level : out natural);
end entity tx_path;

architecture rtl of tx_path is
  component sync_fifo is
    generic (WIDTH : positive := 8);
    port (
      clk   : in  std_ulogic;
      push  : in  std_ulogic;
      din   : in  std_ulogic_vector(WIDTH - 1 downto 0);
      level : out natural
    );
  end component sync_fifo;
begin
  q : component sync_fifo port map (clk => clk, push => push, din => din, level => level);
end architecture rtl;
