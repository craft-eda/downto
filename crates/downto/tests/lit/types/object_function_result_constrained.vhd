-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.f : [return std.standard.bit_vector]
-- CHECK-NEXT: function work.p.g : [std.standard.integer return std.standard.string]
-- CHECK-NEXT: parameter work.p.g.n : std.standard.natural (base std.standard.integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f return bit_vector;
  function g(n : natural) return string;
end;
