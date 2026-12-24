-- Under --strict an attribute specification of an incomplete type after
-- its full declaration is accepted, and decorates the
-- one type once (LRM 5.4.2, 7.2).
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type node;
  type hook is access node;
  type node is record
    count : integer;
    rest : hook;
  end record;
  attribute size : integer;
  attribute size of node : type is 8;
end;
