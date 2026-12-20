-- The largest 128-bit integer decodes; one more is DT0103.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := 170141183460469231731687303715884105727
-- CHECK-NEXT: 1 constant b : (subtype integer) := <error>
-- CHECK-NEXT: p.vhd:106..145: error[DT0103]: integer literal is out of the supported range
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := 170141183460469231731687303715884105727;
  constant b : integer := 170141183460469231731687303715884105728;
end package;
