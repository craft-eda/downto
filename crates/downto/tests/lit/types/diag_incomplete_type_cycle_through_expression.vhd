-- A type defined through itself by way of an incomplete type, through an
-- expression or a subtype indication, is reported once, as DT0306 at the
-- name of the incomplete type (LRM 5.4.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:54..55: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NEXT: t.vhd:152..153: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NEXT: t.vhd:262..263: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: error
-- FILE: t.vhd
package c1 is
  type a;
  type b is array (0 to 1) of a;
  type a is array (0 to b'length) of bit;
end;
package c2 is
  type a;
  type b is array (0 to a'length) of bit;
  type a is array (b'range) of bit;
end;
package c3 is
  type a;
  type r is record
    x : a;
  end record;
  type a is array (0 to 1) of r;
end;
