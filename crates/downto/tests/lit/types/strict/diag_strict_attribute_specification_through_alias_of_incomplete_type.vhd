-- Under --strict an attribute specification whose entity designator is
-- the name of an alias of an incomplete type, before the type's full
-- declaration, is the deviation DT0910 as the type's own name is: the
-- alias denotes the type (LRM 5.4.2, 6.6.1, 7.2). NVC 1.23.1 and GHDL
-- 6.1.0 accept the design.
-- RUN: not downto types --strict p.vhd 2>&1 | FileCheck %s
-- CHECK: p.vhd:37..38: error[DT0910]: type a is incomplete here: before its full declaration it may only be the designated type of an access type, not the name an alias denotes (LRM 5.4.2)
-- CHECK: p.vhd:79..82: error[DT0910]: type a is incomplete here, named through alias al: before its full declaration it may only be the designated type of an access type, not an entity designator of an attribute specification (LRM 5.4.2)
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  type a;
  alias al is a;
  attribute att : integer;
  attribute att of al : type is 1;
  type a is record
    x : integer;
  end record;
end package;
