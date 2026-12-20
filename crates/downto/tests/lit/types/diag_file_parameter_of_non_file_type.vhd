-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: procedure work.p.dump : [std.standard.integer]
-- CHECK-NEXT: parameter work.p.dump.f : std.standard.integer
-- CHECK-NEXT: t.vhd:39..46: error[DT0311]: a file object must be of a file type, and integer is an integer type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  procedure dump(file f : integer);
end;
