-- Types defined through each other by way of an incomplete type form a cycle
-- that no access type breaks (LRM 5.4.2). The classification ends at the
-- cycle, in packages, package instances, processes and subprograms, and the
-- subtypes on it, and the attributes of them, are of unknown class (LRM 9.4).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(rtl) architecture t.vhd
-- CHECK-NEXT:   type r : subtype unknown
-- CHECK-NEXT:   507..528 0 to work.ip.a'length : unknown
-- CHECK-NEXT:   507..508 0 : local
-- CHECK-NEXT:   512..528 work.ip.a'length : unknown
-- CHECK-NEXT:   type w : subtype unknown
-- CHECK-NEXT:   579..585 0 to 1 : local
-- CHECK-NEXT:   579..580 0 : local
-- CHECK-NEXT:   584..585 1 : local
-- CHECK-NEXT:   type q : subtype unknown
-- CHECK-NEXT:   type q : subtype unknown
-- CHECK-NEXT:   614..620 0 to 1 : local
-- CHECK-NEXT:   614..615 0 : local
-- CHECK-NEXT:   619..620 1 : local
-- CHECK-NEXT:   type v : subtype unknown
-- CHECK-NEXT:   706..712 0 to 1 : local
-- CHECK-NEXT:   706..707 0 : local
-- CHECK-NEXT:   711..712 1 : local
-- CHECK-NEXT:   type u : subtype unknown
-- CHECK-NEXT:   type u : subtype unknown
-- CHECK-NEXT:   743..749 0 to 1 : local
-- CHECK-NEXT:   743..744 0 : local
-- CHECK-NEXT:   748..749 1 : local
-- CHECK-NEXT:   780..788 x'length : unknown
-- CHECK-NEXT:   780..781 x : none
-- CHECK-NEXT: work.gp package t.vhd
-- CHECK-NEXT:   generic n : global subtype local
-- CHECK-NEXT:   type b : subtype unknown
-- CHECK-NEXT:   347..353 0 to n : global
-- CHECK-NEXT:   347..348 0 : local
-- CHECK-NEXT:   352..353 n : global
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   380..386 0 to n : global
-- CHECK-NEXT:   380..381 0 : local
-- CHECK-NEXT:   385..386 n : global
-- CHECK-NEXT: work.ip package instance t.vhd
-- CHECK-NEXT:   443..444 2 : local
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT:   type b : subtype unknown
-- CHECK-NEXT:   42..45 bit : local
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   72..75 bit : local
-- CHECK-NEXT:   subtype s : subtype unknown
-- CHECK-NEXT:   type d : subtype unknown
-- CHECK-NEXT:   type c : subtype unknown
-- CHECK-NEXT:   type c : subtype unknown
-- CHECK-NEXT:   168..174 0 to 1 : local
-- CHECK-NEXT:   168..169 0 : local
-- CHECK-NEXT:   173..174 1 : local
-- CHECK-NEXT:   type big : subtype unknown
-- CHECK-NEXT:   203..209 0 to 1 : local
-- CHECK-NEXT:   203..204 0 : local
-- CHECK-NEXT:   208..209 1 : local
-- CHECK-NEXT:   type r : subtype unknown
-- CHECK-NEXT:   235..272 0 to big'length + a'length + c'length : unknown
-- CHECK-NEXT:   235..236 0 : local
-- CHECK-NEXT:   240..272 big'length + a'length + c'length : unknown
-- CHECK-NEXT:   240..261 big'length + a'length : unknown
-- CHECK-NEXT:   240..250 big'length : unknown
-- CHECK-NEXT:   253..261 a'length : unknown
-- CHECK-NEXT:   264..272 c'length : unknown
-- CHECK-NEXT: t.vhd:50..51: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NEXT: t.vhd:108..109: error[DT0306]: type c is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NEXT: t.vhd:358..359: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NEXT: t.vhd:590..591: error[DT0306]: type q is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NEXT: t.vhd:717..718: error[DT0306]: type u is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (bit) of a;
  type a is array (bit) of b;
  type c;
  subtype s is c;
  type d is record f : s; end record;
  type c is array (0 to 1) of d;
  type big is array (0 to 1) of a;
  type r is range 0 to big'length + a'length + c'length;
end;
package gp is
  generic (n : natural);
  type a;
  type b is array (0 to n) of a;
  type a is array (0 to n) of b;
end;
package ip is new work.gp generic map (n => 2);
entity e is end;
architecture rtl of e is
  type r is range 0 to work.ip.a'length;
begin
  process
    type q;
    type w is array (0 to 1) of q;
    type q is array (0 to 1) of w;
    function f (x : q) return natural is
      type u;
      type v is array (0 to 1) of u;
      type u is array (0 to 1) of v;
    begin
      return x'length;
    end;
  begin
    wait;
  end process;
end;
