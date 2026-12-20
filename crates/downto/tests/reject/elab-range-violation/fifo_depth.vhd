library ieee;
use ieee.std_logic_1164.all;

entity fifo_core is
  generic (
    DEPTH : positive range 2 to 1024 := 16;
    WIDTH : positive := 8
  );
  port (
    clk   : in  std_ulogic;
    push  : in  std_ulogic;
    pop   : in  std_ulogic;
    din   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    dout  : out std_ulogic_vector(WIDTH - 1 downto 0);
    count : out natural range 0 to DEPTH
  );
end entity fifo_core;

architecture rtl of fifo_core is
  type ram_t is array (0 to DEPTH - 1) of std_ulogic_vector(WIDTH - 1 downto 0);
  signal ram    : ram_t;
  signal rd, wr : natural range 0 to DEPTH - 1 := 0;
  signal fill   : natural range 0 to DEPTH := 0;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      if push = '1' and fill < DEPTH then
        ram(wr) <= din;
        wr      <= (wr + 1) mod DEPTH;
        if not (pop = '1' and fill > 0) then
          fill <= fill + 1;
        end if;
      elsif pop = '1' and fill > 0 then
        fill <= fill - 1;
      end if;
      if pop = '1' and fill > 0 then
        rd <= (rd + 1) mod DEPTH;
      end if;
    end if;
  end process step;
  dout  <= ram(rd);
  count <= fill;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity rx_buffer is
  generic (FRAMES : positive := 3);
  port (
    clk  : in  std_ulogic;
    push : in  std_ulogic;
    pop  : in  std_ulogic;
    din  : in  std_ulogic_vector(7 downto 0);
    dout : out std_ulogic_vector(7 downto 0)
  );
end entity rx_buffer;

architecture rtl of rx_buffer is
begin
  queue : entity work.fifo_core
    generic map (DEPTH => FRAMES * 512, WIDTH => 8)
    port map (clk => clk, push => push, pop => pop, din => din, dout => dout, count => open);
end architecture rtl;
