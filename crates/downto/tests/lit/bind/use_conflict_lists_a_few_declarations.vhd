-- A conflict between declarations made visible by use clauses names the
-- declarations, the first few in full.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture e.vhd
-- CHECK-NEXT: 480..481 e -> work.e@entity
-- CHECK-NEXT: 500..507 integer -> std.standard.integer@type
-- CHECK-NEXT: 511..512 k -> unresolved
-- CHECK: e.vhd:511..512: error[DT0207]: k is ambiguous: use clauses make constant work.p0.k, constant work.p1.k, constant work.p2.k, constant work.p3.k and 2 more visible, which hide each other
-- CHECK-NOT: error
-- FILE: e.vhd
package p0 is
  constant k : integer := 0;
end package;
package p1 is
  constant k : integer := 1;
end package;
package p2 is
  constant k : integer := 2;
end package;
package p3 is
  constant k : integer := 3;
end package;
package p4 is
  constant k : integer := 4;
end package;
package p5 is
  constant k : integer := 5;
end package;
use work.p0.all;
use work.p1.all;
use work.p2.all;
use work.p3.all;
use work.p4.all;
use work.p5.all;
entity e is
end entity;
architecture a of e is
  constant c : integer := k;
begin
end architecture;
