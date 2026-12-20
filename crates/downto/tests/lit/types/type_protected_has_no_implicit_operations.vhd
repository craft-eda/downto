-- A protected type declares no implicit operations; even equality is
-- absent (LRM 5.6.1).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.counter : protected
-- CHECK-NEXT: procedure work.p.counter.inc : []
-- CHECK-NEXT: function work.p.counter.get : [return std.standard.integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type counter is protected
    procedure inc;
    impure function get return integer;
  end protected;
end;
