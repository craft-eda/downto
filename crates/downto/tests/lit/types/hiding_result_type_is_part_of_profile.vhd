-- RUN: downto types --overloads g t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.g[1] : [return std.standard.integer]
-- CHECK-NEXT: function work.p.g[2] : [return std.standard.boolean]
-- CHECK-NEXT: overloads g
-- CHECK-NEXT: visible work.p.g[1] [return std.standard.integer]
-- CHECK-NEXT: visible work.p.g[2] [return std.standard.boolean]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function g return integer;
  function g return boolean;
end;
