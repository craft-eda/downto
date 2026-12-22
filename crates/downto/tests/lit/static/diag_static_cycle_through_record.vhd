-- A cycle through an incomplete type (LRM 5.4.2) that passes through
-- a record element of the element subtype of an array type is reported once (DT0306);
-- the declarations defined through it are of unknown class, so their
-- attributes report nothing more (LRM 9.4).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   type b : subtype unknown
-- CHECK-NEXT:   42..48 0 to 1 : local
-- CHECK-NEXT:   42..43 0 : local
-- CHECK-NEXT:   47..48 1 : local
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   type rg : subtype unknown
-- CHECK-NEXT:   127..140 0 to b'length : unknown
-- CHECK-NEXT:   127..128 0 : local
-- CHECK-NEXT:   132..140 b'length : unknown
-- CHECK-NEXT:   constant k : unknown subtype local
-- CHECK-NEXT:   168..176 b'length : unknown
-- CHECK-NEXT:   type rk : subtype unknown
-- CHECK-NEXT:   197..203 0 to k : unknown
-- CHECK-NEXT:   197..198 0 : local
-- CHECK-NEXT:   202..203 k : unknown
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a;
  type a is record
    f : b'element;
  end record;
  type rg is range 0 to b'length;
  constant k : natural := b'length;
  type rk is range 0 to k;
end;
