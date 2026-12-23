-- A component instance label in a pathname leads to the design entity the
-- instance is bound to (LRM 8.7): by default, by a configuration
-- specification, and by a component configuration of a configuration
-- declaration that is the root, which binds one instance to another
-- architecture. The locals of the component are not in the path; the
-- objects are those of the bound entity and architecture.
-- RUN: downto elab --arch=last --top work.cfg t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   dflt: work.unit_e(slow) [component unit_e]
-- CHECK-NEXT:     generic w : natural = 2
-- CHECK-NEXT:     constant speed : natural = 2
-- CHECK-NEXT:     signal busy : bit
-- CHECK-NEXT:   spec: work.unit_e(slow) [component other]
-- CHECK-NEXT:     generic w : natural = 3
-- CHECK-NEXT:     constant speed : natural = 3
-- CHECK-NEXT:     signal busy : bit
-- CHECK-NEXT:   conf: work.unit_e(fast) [component unit_e]
-- CHECK-NEXT:     generic w : natural = 4
-- CHECK-NEXT:     constant speed : natural = 40
-- CHECK-NEXT:     signal busy : bit
-- CHECK-NEXT:   probe: block
-- CHECK-NEXT:     constant a : natural = 2
-- CHECK-NEXT:     constant b : natural = 3
-- CHECK-NEXT:     constant c : natural = 40
-- CHECK-NEXT:     external constant .top.dflt.speed : natural -> :top:dflt:speed
-- CHECK-NEXT:     external constant .top.spec.speed : natural -> :top:spec:speed
-- CHECK-NEXT:     external constant .top.conf.speed : natural -> :top:conf:speed
-- CHECK-NEXT:     external signal .top.conf.busy : bit -> :top:conf:busy
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity unit_e is
  generic (W : natural := 1);
end entity;
architecture fast of unit_e is
  constant SPEED : natural := 10 * W;
  signal busy : bit;
begin
end architecture;
architecture slow of unit_e is
  constant SPEED : natural := W;
  signal busy : bit;
begin
end architecture;

entity top is
end entity;
architecture rtl of top is
  component unit_e is
    generic (W : natural := 1);
  end component;
  component other is
    generic (W : natural := 1);
  end component;
  for spec : other use entity work.unit_e(slow);
begin
  dflt : unit_e generic map (W => 2);
  spec : other generic map (W => 3);
  conf : unit_e generic map (W => 4);
  probe : block
    constant a : natural := << constant .top.dflt.speed : natural >>;
    constant b : natural := << constant .top.spec.speed : natural >>;
    constant c : natural := << constant .top.conf.speed : natural >>;
    alias busy_c is << signal .top.conf.busy : bit >>;
  begin
  end block;
end architecture;

configuration cfg of top is
  for rtl
    for conf : unit_e
      use entity work.unit_e(fast);
    end for;
  end for;
end configuration;
