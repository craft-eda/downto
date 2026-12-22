-- A configuration specification without an entity aspect is DT0322, reported
-- by typing (LRM 7.3.2.1); the instance it names is not bound, by it or by
-- default, and is not elaborated. An instance it does not name takes the
-- default binding.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u1: not elaborated
-- CHECK-NEXT:   u2: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : integer = 1
-- CHECK-NEXT: t.vhd:240..244: error[DT0322]: a configuration specification needs an entity aspect: `use entity`, `use configuration` or `use open` (LRM 7.3.2.1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : integer := 1);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (w : integer := 1);
  end component;
  for u1 : leaf generic map (w => 5);
begin
  u1 : leaf;
  u2 : leaf;
end architecture;
