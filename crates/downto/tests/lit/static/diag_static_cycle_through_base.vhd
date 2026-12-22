-- A cycle through an incomplete type (LRM 5.4.2) that passes through
-- 'BASE of an array type (itself DT0330) is reported once (DT0306);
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
-- CHECK-NEXT:   75..81 0 to 1 : local
-- CHECK-NEXT:   75..76 0 : local
-- CHECK-NEXT:   80..81 1 : local
-- CHECK-NEXT:   type rg : subtype unknown
-- CHECK-NEXT:   113..126 0 to a'length : unknown
-- CHECK-NEXT:   113..114 0 : local
-- CHECK-NEXT:   118..126 a'length : unknown
-- CHECK-NEXT:   constant k : unknown subtype local
-- CHECK-NEXT:   154..162 a'length : unknown
-- CHECK-NEXT:   type rk : subtype unknown
-- CHECK-NEXT:   183..189 0 to k : unknown
-- CHECK-NEXT:   183..184 0 : local
-- CHECK-NEXT:   188..189 k : unknown
-- CHECK-NEXT:   type rb : subtype unknown
-- CHECK-NEXT:   210..223 0 to b'length : unknown
-- CHECK-NEXT:   210..211 0 : local
-- CHECK-NEXT:   215..223 b'length : unknown
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NEXT: t.vhd:86..92: error[DT0330]: attribute 'base is allowed only as the prefix of another attribute
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a;
  type a is array (0 to 1) of b'base;
  type rg is range 0 to a'length;
  constant k : natural := a'length;
  type rk is range 0 to k;
  type rb is range 0 to b'length;
end;
