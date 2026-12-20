-- Lexical, syntax and lowering diagnostics are reported together, sorted by file and position.
-- RUN: not downto hir b.vhd a.vhd 2>&1 | FileCheck %s
-- CHECK: work.a package a.vhd
-- CHECK-NEXT: 0 constant c : (subtype integer) := <error>
-- CHECK-NEXT: 1 constant d : (subtype integer) := <missing>
-- CHECK-NEXT: 2 constant e : (subtype integer) := <error>
-- CHECK-NEXT: work.b package b.vhd
-- CHECK-NEXT: 0 constant c : (subtype integer) := (aggregate (=> others 1) (=> 2 3))
-- CHECK-NEXT: a.vhd:40..43: error[DT0016]: integer literal has a negative exponent
-- CHECK-NEXT: a.vhd:70..70: error[DT0101]: expected an expression
-- CHECK-NEXT: a.vhd:99..138: error[DT0103]: integer literal is out of the supported range
-- CHECK-NEXT: b.vhd:40..46: error[DT0112]: 'others' must be the only choice of the last element association
-- CHECK-NOT: {{[a-z]}}
-- FILE: b.vhd
package b is
  constant c : integer := (others => 1, 2 => 3);
end;
-- FILE: a.vhd
package a is
  constant c : integer := 1E-1;
  constant d : integer := ;
  constant e : integer := 170141183460469231731687303715884105728;
end;
