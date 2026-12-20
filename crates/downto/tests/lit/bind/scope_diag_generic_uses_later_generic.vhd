-- A generic is not visible before its declaration (LRM 12.3), so an earlier
-- generic default cannot use a later generic.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 32..39 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 43..44 b -> unresolved
-- CHECK-NEXT: 54..61 natural -> std.standard.natural@subtype
-- CHECK-NEXT: e.vhd:43..44: error[DT0213]: b is used before its declaration
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  generic (
    a : natural := b;
    b : natural := 1);
end entity;
