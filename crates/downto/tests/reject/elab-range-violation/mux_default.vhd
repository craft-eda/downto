library ieee;
use ieee.std_logic_1164.all;

entity lane_mux is
  generic (
    LANES       : positive := 4;
    DEFAULT_SEL : natural := 0
  );
  port (
    clk    : in  std_ulogic;
    next_l : in  std_ulogic;
    inputs : in  std_ulogic_vector(LANES - 1 downto 0);
    q      : out std_ulogic
  );
end entity lane_mux;

architecture rtl of lane_mux is
  signal sel : natural range 0 to LANES - 1 := DEFAULT_SEL;
begin
  rotate : process (clk) is
  begin
    if rising_edge(clk) and next_l = '1' then
      sel <= (sel + 1) mod LANES;
    end if;
  end process rotate;
  q <= inputs(sel);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity serdes_tx is
  generic (WIDTH : positive := 8);
  port (clk, shift : in std_ulogic; word : in std_ulogic_vector(WIDTH - 1 downto 0); line_out : out std_ulogic);
end entity serdes_tx;

architecture rtl of serdes_tx is
begin
  mux : entity work.lane_mux
    generic map (LANES => WIDTH, DEFAULT_SEL => WIDTH)
    port map (clk => clk, next_l => shift, inputs => word, q => line_out);
end architecture rtl;
