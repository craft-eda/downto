-- A configuration specification needs an entity aspect (LRM 7.3.2.1), DT0322,
-- and one for all or others instances of a component is the last for that
-- component in its declarative part (7.3.1), DT0391, reported at the
-- component name of each specification after it. A specification for one
-- component after an all specification for another is no fault.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.leaf entity t.vhd
-- CHECK-NEXT:   generic work.leaf.w : std.standard.integer
-- CHECK-NEXT: work.leaf(a) architecture t.vhd
-- CHECK-NEXT: work.other entity t.vhd
-- CHECK-NEXT: work.other(rtl) architecture t.vhd
-- CHECK-NEXT:   generic work.other(rtl).leaf.w : std.standard.integer
-- CHECK-NEXT: t.vhd:323..327: error[DT0322]: a configuration specification needs an entity aspect: `use entity`, `use configuration` or `use open` (LRM 7.3.2.1)
-- CHECK-NEXT: t.vhd:434..438: error[DT0391]: a configuration specification for `others` instances of component leaf comes before this one in the same declarative part, so it is not the last for that component (LRM 7.3.1)
-- CHECK-NEXT: t.vhd:476..481: error[DT0391]: a configuration specification for `all` instances of component spare comes before this one in the same declarative part, so it is not the last for that component (LRM 7.3.1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : integer := 1);
end entity;
architecture a of leaf is
begin
end architecture;
entity other is
end entity;
architecture rtl of other is
  component leaf is
    generic (w : integer := 1);
  end component;
  component spare is
  end component;
  for u1 : leaf use entity work.leaf(a);
  for u2 : leaf generic map (w => 5);
  for all : spare use open;
  for others : leaf use entity work.leaf(a);
  for u3 : leaf use entity work.leaf(a);
  for all : spare use open;
begin
  u1 : leaf;
  u2 : leaf;
  u3 : leaf;
  s1 : spare;
end architecture;
