-- An instance and a configuration specification that name a component by an
-- alias associate the generics and ports of the component (LRM 6.6.1,
-- 6.5.7, 7.3.1, 11.7.1), here of types an actual is checked against; the
-- maps of a binding indication read the component's locals.
-- diag_component_alias_maps.vhd is the twin.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
entity leaf is
  generic (size : integer);
  port (d : in bit);
end entity;
architecture rtl of leaf is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  component cell is
    generic (w : integer);
    port (x : in bit);
  end component;
  alias ca is cell;
  signal s : bit;
  for u1 : ca use entity work.leaf(rtl)
    generic map (size => w + 1) port map (d => x);
begin
  u1 : ca generic map (w => 1) port map (x => s);
  u2 : component ca generic map (2) port map (s);
end architecture;
