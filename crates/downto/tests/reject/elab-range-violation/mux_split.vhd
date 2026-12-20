library ieee;
use ieee.std_logic_1164.all;

entity mux_tree is
  generic (WIDTH : positive := 8);
  port (
    inputs : in  std_ulogic_vector(WIDTH - 1 downto 0);
    sel    : in  natural range 0 to WIDTH - 1;
    y      : out std_ulogic
  );
end entity mux_tree;

architecture rec of mux_tree is
  constant LO_W : natural := WIDTH / 2 - 1;
  signal lo_y, hi_y : std_ulogic;
begin
  base : if WIDTH = 1 generate
    y <= inputs(0);
  else generate
    lo : entity work.mux_tree
      generic map (WIDTH => LO_W)
      port map (inputs => inputs(LO_W - 1 downto 0), sel => sel mod LO_W, y => lo_y);
    hi : entity work.mux_tree
      generic map (WIDTH => WIDTH - LO_W)
      port map (inputs => inputs(WIDTH - 1 downto LO_W), sel => (sel - LO_W) mod (WIDTH - LO_W), y => hi_y);
    y <= lo_y when sel < LO_W else hi_y;
  end generate base;
end architecture rec;
