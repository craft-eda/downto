-- Parameters and results are typed by their subtype indications; the
-- signature lists the parameter types and the result (LRM 4.5.3).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.add : [std.standard.integer, std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.p.add.a : std.standard.integer
-- CHECK-NEXT: parameter work.p.add.b : std.standard.integer
-- CHECK-NEXT: procedure work.p.swap : [std.standard.bit, std.standard.bit]
-- CHECK-NEXT: parameter work.p.swap.x : std.standard.bit
-- CHECK-NEXT: parameter work.p.swap.y : std.standard.bit
-- CHECK-NEXT: function work.p.now_ns : [return std.standard.time]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function add(a, b : integer) return integer;
  procedure swap(variable x, y : inout bit);
  impure function now_ns return time;
end;
