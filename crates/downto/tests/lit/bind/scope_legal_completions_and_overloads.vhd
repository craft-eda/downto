-- Deferred constants, incomplete types and subprogram specifications are
-- completed later in the same region (LRM 4.2, 5.4.2, 6.4.2.4); overloads with
-- different profiles are not homographs (LRM 12.3). A completion and the
-- declaration it completes are one declaration: uses of an incomplete type
-- denote its full declaration, and uses of a deferred constant in the package
-- body denote the deferred declaration.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 28..35 integer -> std.standard.integer@type
-- CHECK-NEXT: 71..75 node -> work.p.node@type
-- CHECK-NEXT: 115..118 ptr -> work.p.ptr@type
-- CHECK-NEXT: 152..159 integer -> std.standard.integer@type
-- CHECK-NEXT: 168..175 integer -> std.standard.integer@type
-- CHECK-NEXT: 195..198 bit -> std.standard.bit@type
-- CHECK-NEXT: 207..214 integer -> std.standard.integer@type
-- CHECK-NEXT: work.p package body e.vhd
-- CHECK-NEXT: 262..269 integer -> std.standard.integer@type
-- CHECK-NEXT: 294..301 integer -> std.standard.integer@type
-- CHECK-NEXT: 310..317 integer -> std.standard.integer@type
-- CHECK-NEXT: 340..341 c -> work.p.c@constant
-- CHECK-NEXT: 377..380 bit -> std.standard.bit@type
-- CHECK-NEXT: 389..396 integer -> std.standard.integer@type
-- CHECK-NEXT: 419..420 c -> work.p.c@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant c : integer;
  type node;
  type ptr is access node;
  type node is record
    next_node : ptr;
  end record;
  function f (x : integer) return integer;
  function f (x : bit) return integer;
end package;
package body p is
  constant c : integer := 5;
  function f (x : integer) return integer is
  begin
    return c;
  end function;
  function f (x : bit) return integer is
  begin
    return c;
  end function;
end package body;
