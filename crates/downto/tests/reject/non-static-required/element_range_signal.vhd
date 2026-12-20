library ieee;
use ieee.std_logic_1164.all;

entity scratch_ram is
  port (
    clk   : in  std_ulogic;
    words : in  positive range 1 to 64;
    we    : in  std_ulogic;
    addr  : in  natural range 0 to 63;
    din   : in  std_ulogic_vector(7 downto 0);
    dout  : out std_ulogic_vector(7 downto 0)
  );
end entity scratch_ram;

architecture rtl of scratch_ram is
  type ram_t is array (0 to 63) of std_ulogic_vector(7 downto 0);
  signal ram : ram_t;
begin
  access_p : process (clk) is
  begin
    if rising_edge(clk) then
      if we = '1' then
        ram(addr) <= din;
      end if;
      dout <= ram(addr);
    end if;
  end process access_p;

  guard_g : for i in 0 to words generate
  begin
  end generate guard_g;
end architecture rtl;
