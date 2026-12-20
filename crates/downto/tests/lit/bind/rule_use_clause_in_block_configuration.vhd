-- A use clause in a block configuration makes its names visible in the
-- configuration items it encloses, such as the actuals of a binding
-- indication (LRM 3.4.2, 12.4).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: 369..370 p -> work.p@package
-- CHECK: 441..442 k -> work.p.k@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant k : natural := 4;
end package;
entity leaf is
  generic (w : natural := 1);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component comp is
    generic (w : natural := 1);
  end component;
begin
  u : comp;
end architecture;
configuration c of top is
  for rtl
    use work.p.all;
    for u : comp
      use entity work.leaf(a) generic map (w => k);
    end for;
  end for;
end configuration;
