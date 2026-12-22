-- A type defined through itself by way of an incomplete type is reported
-- once (LRM 5.4.2). Its subtype, and those that it is an element of in this
-- unit or another, are of unknown class, so a bound that needs one of their
-- attributes to be locally static is not reported again (LRM 5.2.3.1, 9.4).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:50..51: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type a;
  type b is array (bit) of a;
  type a is array (bit) of b;
  type big is array (0 to 1) of a;
  subtype sb is big;
  type r is range 0 to big'length + sb'length + a'length + b'length;
  constant k : natural := a'length;
  type r2 is range 0 to k;
end;
use work.p.all;
package p2 is
  type big2 is array (0 to 1) of a;
  type r3 is range 0 to big2'length + a'length + k;
end;
