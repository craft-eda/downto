-- An alias may denote an implicitly declared operation.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: alias work.p.plus : implicit "+" of std.standard.integer [std.standard.integer, std.standard.integer return std.standard.integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  alias plus is "+" [integer, integer return integer];
end;
