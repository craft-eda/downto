-- A type mark in a subtype indication or a qualified expression shall
-- denote a type or subtype (LRM 6.3, 9.3.5); a constant is the wrong kind.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 62..69 integer -> std.standard.integer@type
-- CHECK-NEXT: 89..90 c -> work.e(a).c@constant
-- CHECK-NEXT: 107..114 integer -> std.standard.integer@type
-- CHECK-NEXT: 118..119 c -> work.e(a).c@constant
-- CHECK-NEXT: e.vhd:89..90: error[DT0218]: c denotes constant c, not a type or subtype
-- CHECK-NEXT: e.vhd:118..119: error[DT0218]: c denotes constant c, not a type or subtype
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  constant c : integer := 1;
  signal s : c;
  constant q : integer := c'(2);
begin
end architecture;
