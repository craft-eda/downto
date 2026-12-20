library ieee;
use ieee.std_logic_1164.all;

entity pipe_reg is
  generic (WIDTH : positive := 8);
  port (
    clk : in  std_ulogic;
    en  : in  std_ulogic;
    d   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    q   : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity pipe_reg;

architecture rtl of pipe_reg is
begin
  latch : process (clk) is
  begin
    if rising_edge(clk) and en = '1' then
      q <= d;
    end if;
  end process latch;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity addr_stage is
  generic (BUS_W : positive := 16);
  port (
    clk      : in  std_ulogic;
    valid    : in  std_ulogic;
    addr_in  : in  std_ulogic_vector(BUS_W - 1 downto 0);
    addr_out : out std_ulogic_vector(BUS_W - 1 downto 0)
  );
end entity addr_stage;

architecture rtl of addr_stage is
begin
  r : entity work.pipe_reg
    generic map (WIDTH => BUS_W / 2)
    port map (clk => clk, en => valid, d => addr_in, q => addr_out);
end architecture rtl;
