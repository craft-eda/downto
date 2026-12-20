-- Interface packages with a box, a default or an explicit generic map.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 package a is new work.gp generic map (<>)
-- CHECK-NEXT: 1 package b is new work.gp generic map (default)
-- CHECK-NEXT: 2 package c is new work.gp generic map ((=> t bit))
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  generic (
    package a is new work.gp generic map (<>);
    package b is new work.gp generic map (default);
    package c is new work.gp generic map (t => bit)
  );
end package;
