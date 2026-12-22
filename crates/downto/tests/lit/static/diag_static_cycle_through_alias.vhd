-- A cycle through an incomplete type (LRM 5.4.2) that passes through
-- an alias of an array type is reported once (DT0306);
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
-- CHECK-NEXT:   92..98 0 to 1 : local
-- CHECK-NEXT:   92..93 0 : local
-- CHECK-NEXT:   97..98 1 : local
-- CHECK-NEXT:   type rg : subtype unknown
-- CHECK-NEXT:   126..139 0 to a'length : unknown
-- CHECK-NEXT:   126..127 0 : local
-- CHECK-NEXT:   131..139 a'length : unknown
-- CHECK-NEXT:   constant k : unknown subtype local
-- CHECK-NEXT:   167..175 a'length : unknown
-- CHECK-NEXT:   type rk : subtype unknown
-- CHECK-NEXT:   196..202 0 to k : unknown
-- CHECK-NEXT:   196..197 0 : local
-- CHECK-NEXT:   201..202 k : unknown
-- CHECK-NEXT:   type rb : subtype unknown
-- CHECK-NEXT:   223..236 0 to b'length : unknown
-- CHECK-NEXT:   223..224 0 : local
-- CHECK-NEXT:   228..236 b'length : unknown
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a;
  alias al is b;
  type a is array (0 to 1) of al;
  type rg is range 0 to a'length;
  constant k : natural := a'length;
  type rk is range 0 to k;
  type rb is range 0 to b'length;
end;
