-- Methods of a protected body are bodies of their own.
-- RUN: downto hir --bodies p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 type counter protected
-- CHECK-NEXT: 0 procedure inc
-- CHECK-NEXT: work.p package body p.vhd
-- CHECK-NEXT: 0 type counter protected body
-- CHECK-NEXT: 0 variable n : (subtype integer) := 0
-- CHECK-NEXT: 1 procedure inc body
-- CHECK-NEXT: body procedure inc
-- CHECK-NEXT: variable-assign n := (+ n 1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  type counter is protected
    procedure inc;
  end protected;
end package;
package body p is
  type counter is protected body
    variable n : integer := 0;
    procedure inc is
    begin
      n := n + 1;
    end procedure;
  end protected body;
end package body;
