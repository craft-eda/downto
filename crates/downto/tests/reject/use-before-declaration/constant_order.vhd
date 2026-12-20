library ieee;
use ieee.std_logic_1164.all;

entity line_buffer is
  generic (LINE_PIXELS : positive := 640; PIXEL_BITS : positive := 10);
  port (
    clk   : in  std_ulogic;
    we    : in  std_ulogic;
    x     : in  natural range 0 to LINE_PIXELS - 1;
    pixel : in  std_ulogic_vector(PIXEL_BITS - 1 downto 0);
    tap   : out std_ulogic_vector(PIXEL_BITS - 1 downto 0)
  );
end entity line_buffer;

architecture rtl of line_buffer is
  constant DEPTH     : positive := 2 ** ADDR_BITS;
  constant ADDR_BITS : positive := 10;
  type ram_t is array (0 to LINE_PIXELS - 1) of std_ulogic_vector(PIXEL_BITS - 1 downto 0);
  signal ram : ram_t;
begin
  assert LINE_PIXELS <= DEPTH report "line does not fit" severity failure;
  process (clk) is
  begin
    if rising_edge(clk) then
      if we = '1' then
        ram(x) <= pixel;
      end if;
      tap <= ram(x);
    end if;
  end process;
end architecture rtl;
