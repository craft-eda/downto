-- A protected type declares its methods; its body declares their bodies and local items.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 type counter protected
-- CHECK-NEXT: 0 procedure inc
-- CHECK-NEXT: 1 impure function get return integer [mark integer]
-- CHECK-NEXT: work.p package body p.vhd
-- CHECK-NEXT: 0 type counter protected body
-- CHECK-NEXT: 0 variable n : (subtype integer) := 0
-- CHECK-NEXT: 1 procedure inc body
-- CHECK-NEXT: 2 impure function get body return integer [mark integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  type counter is protected
    procedure inc;
    impure function get return integer;
  end protected;
end package;
package body p is
  type counter is protected body
    variable n : integer := 0;
    procedure inc is
    begin
      n := n + 1;
    end procedure;
    impure function get return integer is
    begin
      return n;
    end function;
  end protected body;
end package body;
