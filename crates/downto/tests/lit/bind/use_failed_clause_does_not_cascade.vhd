-- A use clause naming a missing package is diagnosed once; the names it might
-- have made visible are not reported again.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture e.vhd
-- CHECK-NEXT: 62..63 e -> work.e@entity
-- CHECK-NEXT: 82..89 integer -> std.standard.integer@type
-- CHECK-NEXT: 93..94 k -> unresolved
-- CHECK-NEXT: 111..118 integer -> std.standard.integer@type
-- CHECK-NEXT: 122..123 k -> unresolved
-- CHECK: e.vhd:9..14: error[DT0202]: no design unit work.nopkg
-- CHECK-NOT: error
-- FILE: e.vhd
use work.nopkg.all;
entity e is
end entity;
architecture a of e is
  constant c : integer := k;
  constant d : integer := k + 1;
begin
end architecture;
