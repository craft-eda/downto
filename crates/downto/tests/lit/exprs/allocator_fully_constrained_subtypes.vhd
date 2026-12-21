-- The subtype of an allocator with an array or record constraint that
-- leaves it fully constrained, or of a scalar type without a constraint
-- (LRM 9.3.7); both reference tools accept them.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 363..364 x : work.p.rp
-- CHECK-NEXT: 368..386 new rec(a(0 to 3)) : work.p.rp
-- CHECK-NEXT: 378..384 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 378..379 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 383..384 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 392..393 m : work.p.mp
-- CHECK-NEXT: 397..420 new mem(0 to 3)(0 to 7) : work.p.mp
-- CHECK-NEXT: 405..411 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 405..406 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 410..411 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 413..419 0 to 7 : std.standard.integer range
-- CHECK-NEXT: 413..414 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 418..419 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 426..427 i : work.p.ip
-- CHECK-NEXT: 431..442 new integer : work.p.ip
-- CHECK-NEXT: 448..449 b : work.p.bp
-- CHECK-NEXT: 453..475 new bit_vector(0 to 3) : work.p.bp
-- CHECK-NEXT: 468..474 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 468..469 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 473..474 3 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record a : bit_vector; end record;
  type mem is array (natural range <>) of bit_vector;
  type rp is access rec;
  type mp is access mem;
  type ip is access integer;
  type bp is access bit_vector;
end;
package body p is
  procedure q is
    variable x : rp;
    variable m : mp;
    variable i : ip;
    variable b : bp;
  begin
    x := new rec(a(0 to 3));
    m := new mem(0 to 3)(0 to 7);
    i := new integer;
    b := new bit_vector(0 to 3);
  end;
end;
