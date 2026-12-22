-- Before the end of its full declaration, a type declared by an incomplete
-- type declaration may be named only as the type mark of the designated
-- subtype of an access type definition, without a constraint (LRM 5.4.2).
-- Each other name of it is DT0306 once: an attribute prefix in a range or
-- an initial value, the type mark of a qualified expression or a
-- conversion, also inside a subprogram body declared before the full
-- declaration, its statements included. The operations of the type are
-- declared with its full declaration, so nothing more is reported for an
-- expression that holds such a name. Names after the full declaration and
-- the plain designated subtype of an access type are accepted.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:67..68: error[DT0306]: type a is incomplete here: as the designated subtype of an access type it takes no constraint or resolution before its full declaration
-- CHECK-NEXT: t.vhd:102..103: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NEXT: t.vhd:146..147: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NEXT: t.vhd:197..198: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NEXT: t.vhd:468..469: error[DT0306]: type d is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NEXT: t.vhd:495..496: error[DT0306]: type d is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type a;
  type acc is access a;
  type ce is access a(0 to 1);
  type b is array (0 to a'length) of bit;
  constant k : boolean := a'("01") = "01";
  constant m : integer := integer(a'high);
  function f return integer;
  type a is array (0 to 1) of bit;
  constant ok : integer := a'length;
  type c;
  type cc is access c;
  type c is record
    x : integer;
  end record;
end;
package body p is
  type d;
  procedure q is
    variable n : integer := d'length;
  begin
    n := d'length;
  end;
  type d is array (0 to 3) of bit;
  function f return integer is
  begin
    return d'length;
  end;
end;
