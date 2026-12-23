-- The names in the header of the root and of a component declaration are
-- bound (LRM 8.7): the defaults of the root read the generics before them,
-- a port subtype the generics, and the default of the component's generic
-- a generic of the root, elaborated before it.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic g1 : integer = 2
-- CHECK-NEXT:   generic g2 : integer = 2
-- CHECK-NEXT:   port p : in bit_vector(1 downto 0)
-- CHECK-NEXT:   constant k : integer = 5
-- CHECK-NEXT:   external constant .top.g1 : integer -> :top:g1
-- CHECK-NEXT:   external constant .top.g1 : integer -> :top:g1
-- CHECK-NEXT:   external constant .top.g1 : integer -> :top:g1
-- CHECK-NEXT:   c: work.comp(a) [component comp]
-- CHECK-NEXT:     generic cg : integer = 2
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (g1 : integer := 2; g2 : integer := << constant .top.g1 : integer >>);
  port (p : in bit_vector(<< constant .top.g1 : integer >> - 1 downto 0) := (others => '0'));
end entity;
architecture rtl of top is
  constant k : integer := 5;
  component comp is
    generic (cg : integer := << constant .top.g1 : integer >>);
  end component;
begin
  c : comp;
end architecture;
entity comp is generic (cg : integer := 0); end; architecture a of comp is begin end;
