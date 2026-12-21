package probe2_pkg is
  type mode_t is (\Ext\, \ext\, plain);
end package;

use work.probe2_pkg.all;
entity \Leaf\ is
  generic (N : integer := 5; S : string := "a""b"; M : mode_t := plain;
           T : time := -1 ns; K : integer := -7);
  port (\D\ : in bit_vector(1 downto 0));
end entity;
architecture \Arch\ of \Leaf\ is
  signal \Sig\ : bit_vector(2 downto 0);
  signal \sig\ : bit_vector(3 downto 0);
begin
end architecture;

use work.probe2_pkg.all;
entity probe2_top is end entity;
architecture rtl of probe2_top is
  signal v : bit_vector(1 downto 0);
begin
  \U1\ : entity work.\Leaf\ generic map (M => \Ext\, T => -3 ps) port map (\D\ => v);
  \u1\ : entity work.\Leaf\ generic map (N => 6, M => \ext\) port map (\D\ => v);
  \Blk\ : block
    signal \MiXed\ : bit;
  begin
  end block;
end architecture;
