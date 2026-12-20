-- An interface list is entered where it stands in its region: a generic is
-- visible to later generics and ports but not to earlier ones, and the
-- entity's own declarations follow its ports (LRM 6.5.6, 12.2).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 38..39 b -> unresolved
-- CHECK: 74..75 b -> work.e.b@generic
-- CHECK: 101..102 k -> unresolved
-- CHECK: e.vhd:38..39: error[DT0213]: b is used before its declaration
-- CHECK: e.vhd:101..102: error[DT0213]: k is used before its declaration
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  generic (a : natural := b; b : natural := 1; c : natural := b);
  port (p : bit_vector(k - 1 downto 0));
  constant k : natural := 2;
end entity;
