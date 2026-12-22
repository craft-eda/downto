-- A configuration specification that binds an instance a specification before
-- it binds already is an error of its elaboration (LRM 7.3.1), DT0447, at the
-- later specification; the instance is not elaborated. A specification
-- without an entity aspect (7.3.2.1) and one after an all specification for
-- the same component (7.3.1) are reported by typing, DT0445 and DT0446.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u1: not elaborated
-- CHECK-NEXT:   u2: not elaborated
-- CHECK-NEXT:   u3: not elaborated
-- CHECK-NEXT: t.vhd:331..335: error[DT0447]: this configuration specification binds instance u1 of component leaf, which a configuration specification before it binds already (LRM 7.3.1) (in instance :top:u1)
-- CHECK-NEXT: t.vhd:372..376: error[DT0445]: a configuration specification needs an entity aspect: `use entity`, `use configuration` or `use open` (LRM 7.3.2.1)
-- CHECK-NEXT: t.vhd:411..415: error[DT0447]: this configuration specification binds instance u2 of component leaf, which a configuration specification before it binds already (LRM 7.3.1) (in instance :top:u2)
-- CHECK-NEXT: t.vhd:452..456: error[DT0446]: a configuration specification for `all` instances of component leaf comes before this one in the same declarative part, so it is not the last for that component (LRM 7.3.1)
-- CHECK-NEXT: t.vhd:452..456: error[DT0447]: this configuration specification binds instance u3 of component leaf, which a configuration specification before it binds already (LRM 7.3.1) (in instance :top:u3)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : integer := 1);
end entity;
architecture a of leaf is
begin
end architecture;
architecture b of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (w : integer := 1);
  end component;
  for u1 : leaf use entity work.leaf(a);
  for u1 : leaf use entity work.leaf(b);
  for u2 : leaf generic map (w => 5);
  for all : leaf use entity work.leaf(a);
  for u3 : leaf use entity work.leaf(b);
begin
  u1 : leaf;
  u2 : leaf;
  u3 : leaf;
end architecture;
