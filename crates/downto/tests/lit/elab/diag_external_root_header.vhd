-- The names in the header of the root are bound like any other (LRM 8.7):
-- a default may read a generic before it, and a port subtype the generics,
-- which are elaborated before the ports (LRM 14.3.2, 14.3.3), but a default
-- that reads a constant of the architecture reads it before it is
-- elaborated (LRM 14.2), so the generic has no value and the statements are
-- not elaborated.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic g1 : integer = 2
-- CHECK-NEXT:   generic g2 : integer = 2
-- CHECK-NEXT:   generic g3 : ?
-- CHECK-NEXT:   port p : in bit_vector(1 downto 0)
-- CHECK-NEXT:   constant k : integer = 5
-- CHECK-NEXT:   external constant .top.g1 : integer -> :top:g1
-- CHECK-NEXT:   external constant .top.k : integer -> :top:k
-- CHECK-NEXT:   external constant .top.g1 : integer -> :top:g1
-- CHECK-NEXT:   external constant .top.g1 : integer -> :top:g1
-- CHECK-NEXT:   statements: not elaborated, a generic has no value
-- CHECK-NEXT: t.vhd:110..141: error[DT0465]: k at :top:k is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (g1 : integer := 2; g2 : integer := << constant .top.g1 : integer >>; g3 : integer := << constant .top.k : integer >>);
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
