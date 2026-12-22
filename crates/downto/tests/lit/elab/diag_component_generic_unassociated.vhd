-- A formal generic type or package, or a generic subprogram without an
-- interface subprogram default, that the binding of a component instance
-- leaves without an actual is DT0444 at the instance (LRM 6.5.6.2, 7.3.3);
-- a generic subprogram with a default needs no actual.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u1: not elaborated
-- CHECK-NEXT:   u2: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     generic w : integer = 1
-- CHECK-NEXT:   u3: not elaborated
-- CHECK-NEXT: t.vhd:472..476: error[DT0444]: generic type t of entity work.leaf has no actual in the binding of the component instance and no default (LRM 6.5.6.2, 7.3.3) (in instance :top:u1)
-- CHECK-NEXT: t.vhd:533..536: error[DT0444]: generic subprogram f of entity work.sub has no actual in the binding of the component instance and no default (LRM 6.5.6.2, 7.3.3) (in instance :top:u3)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (type t; w : integer := 1);
end entity;
architecture a of leaf is
begin
end architecture;
entity sub is
  generic (function f (x : integer) return integer;
           function g (x : integer) return integer is <>);
end entity;
architecture a of sub is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (w : integer := 1);
  end component;
  component sub is
  end component;
begin
  u1 : leaf;
  u2 : entity work.leaf generic map (t => bit);
  u3 : sub;
end architecture;
