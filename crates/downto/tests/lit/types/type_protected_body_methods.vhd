-- Methods of a protected type are subprograms of the protected
-- declaration; the body is a separate declaration that is not a type.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.counter : protected
-- CHECK-NEXT: procedure work.p.counter.inc : [std.standard.integer]
-- CHECK-NEXT: parameter work.p.counter.inc.by : std.standard.integer
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: variable work.p(body).counter.n : std.standard.integer
-- CHECK-NEXT: procedure work.p(body).counter.inc : [std.standard.integer]
-- CHECK-NEXT: parameter work.p(body).counter.inc.by : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type counter is protected
    procedure inc(by : integer);
  end protected;
end;
package body p is
  type counter is protected body
    variable n : integer := 0;
    procedure inc(by : integer) is
    begin
      n := n + by;
    end procedure;
  end protected body;
end;
