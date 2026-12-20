-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.period : std.standard.time
-- CHECK-NEXT: constant work.p.delays : std.standard.time_vector(0 to 1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant period : time := 10 ns;
  constant delays : time_vector(0 to 1) := (1 ns, 2 ns);
end;
