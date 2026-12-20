-- An attribute designator that is neither predefined nor a visible
-- attribute declaration denotes nothing (LRM 8.6, 12.3); a constant is not
-- an attribute either.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 62..69 integer -> std.standard.integer@type
-- CHECK-NEXT: 89..92 bit -> std.standard.bit@type
-- CHECK-NEXT: 109..116 integer -> std.standard.integer@type
-- CHECK-NEXT: 120..121 s -> work.e(a).s@signal
-- CHECK-NEXT: 122..126 nope -> unresolved
-- CHECK-NEXT: 143..150 integer -> std.standard.integer@type
-- CHECK-NEXT: 154..155 s -> work.e(a).s@signal
-- CHECK-NEXT: 156..157 c -> unresolved
-- CHECK-NEXT: e.vhd:122..126: error[DT0206]: no attribute nope is visible
-- CHECK-NEXT: e.vhd:156..157: error[DT0206]: no attribute c is visible
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  constant c : integer := 1;
  signal s : bit;
  constant k : integer := s'nope;
  constant j : integer := s'c;
begin
end architecture;
