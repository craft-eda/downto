-- A cycle through an incomplete type (LRM 5.4.2) that passes through
-- a subtype declared by 'ELEMENT of an array type is reported once (DT0306);
-- the declarations defined through it are of unknown class, so their
-- attributes report nothing more (LRM 9.4).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   type b : subtype unknown
-- CHECK-NEXT:   42..48 0 to 1 : local
-- CHECK-NEXT:   42..43 0 : local
-- CHECK-NEXT:   47..48 1 : local
-- CHECK-NEXT:   subtype s : subtype unknown
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   101..107 0 to 1 : local
-- CHECK-NEXT:   101..102 0 : local
-- CHECK-NEXT:   106..107 1 : local
-- CHECK-NEXT:   type rg : subtype unknown
-- CHECK-NEXT:   134..147 0 to a'length : unknown
-- CHECK-NEXT:   134..135 0 : local
-- CHECK-NEXT:   139..147 a'length : unknown
-- CHECK-NEXT:   constant k : unknown subtype local
-- CHECK-NEXT:   175..183 a'length : unknown
-- CHECK-NEXT:   type rk : subtype unknown
-- CHECK-NEXT:   204..210 0 to k : unknown
-- CHECK-NEXT:   204..205 0 : local
-- CHECK-NEXT:   209..210 k : unknown
-- CHECK-NEXT:   type rb : subtype unknown
-- CHECK-NEXT:   231..244 0 to b'length : unknown
-- CHECK-NEXT:   231..232 0 : local
-- CHECK-NEXT:   236..244 b'length : unknown
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a;
  subtype s is b'element;
  type a is array (0 to 1) of s;
  type rg is range 0 to a'length;
  constant k : natural := a'length;
  type rk is range 0 to k;
  type rb is range 0 to b'length;
end;
