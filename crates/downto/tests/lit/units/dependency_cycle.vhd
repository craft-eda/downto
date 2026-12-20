-- A dependency cycle is reported once, at the first unit on it; the order still lists every unit.
-- RUN: not downto units p.vhd 2>&1 | FileCheck %s
-- CHECK: work.a package
-- CHECK-NEXT: deps work.b
-- CHECK-NEXT: work.b package
-- CHECK-NEXT: deps work.a
-- CHECK-NEXT: order work.a
-- CHECK-NEXT: order work.b
-- CHECK-NEXT: p.vhd:9..10: error[DT0211]: circular dependency: work.a -> work.b -> work.a
-- CHECK-NOT: error
-- FILE: p.vhd
use work.b.all;
package a is
end;
use work.a.all;
package b is
end;
