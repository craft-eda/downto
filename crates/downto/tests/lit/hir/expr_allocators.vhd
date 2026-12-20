-- Allocators take a qualified expression or a subtype indication.
-- RUN: downto hir --bodies p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 type ip access (subtype integer)
-- CHECK-NEXT: 1 implicit ip
-- CHECK-NEXT: 2 type sp access (subtype string)
-- CHECK-NEXT: 3 implicit sp
-- CHECK-NEXT: 4 procedure make
-- CHECK-NEXT: work.p package body p.vhd
-- CHECK-NEXT: 0 procedure make body
-- CHECK-NEXT: body procedure make
-- CHECK-NEXT: 0 variable a : (subtype ip) := (new (subtype integer))
-- CHECK-NEXT: 1 variable b : (subtype ip) := (new (qualified integer (paren 5)))
-- CHECK-NEXT: 2 variable c : (subtype sp) := (new (subtype string (index (to 1 4))))
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  type ip is access integer;
  type sp is access string;
  procedure make;
end package;
package body p is
  procedure make is
    variable a : ip := new integer;
    variable b : ip := new integer'(5);
    variable c : sp := new string(1 to 4);
  begin
  end procedure;
end package body;
