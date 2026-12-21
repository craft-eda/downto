-- The parameters of a method and the result of a function method are not
-- of an access or file type and have no access subelement (LRM 5.6.2); an
-- interface object of a protected type has no default (LRM 6.5.2); a
-- variable of a protected type has no initial value and is not declared
-- inside the body of its own type, also in a method of it (LRM 6.4.2.4).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:223..224: error[DT0387]: a parameter of a method of a protected type cannot be of access type ip (LRM 5.6.2)
-- CHECK-NEXT: t.vhd:262..263: error[DT0387]: a parameter of a method of a protected type cannot be of file type txt (LRM 5.6.2)
-- CHECK-NEXT: t.vhd:301..302: error[DT0387]: a parameter of a method of a protected type cannot be of type holder, which has an access subelement (LRM 5.6.2)
-- CHECK-NEXT: t.vhd:350..351: error[DT0387]: a parameter of a method of a protected type cannot be of type holders, which has an access subelement (LRM 5.6.2)
-- CHECK-NEXT: t.vhd:387..391: error[DT0387]: a function method of a protected type cannot return a value of access type ip (LRM 5.6.2)
-- CHECK-NEXT: t.vhd:423..431: error[DT0387]: a function method of a protected type cannot return a value of type holder, which has an access subelement (LRM 5.6.2)
-- CHECK-NEXT: t.vhd:578..579: error[DT0387]: an interface object of protected type other cannot have a default expression (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:649..653: error[DT0387]: a variable inside the body of protected type store cannot be of that type (LRM 6.4.2.4)
-- CHECK-NEXT: t.vhd:1176..1181: error[DT0387]: a variable inside the body of protected type other cannot be of that type (LRM 6.4.2.4)
-- CHECK-NEXT: t.vhd:1283..1284: error[DT0387]: an interface object of protected type other cannot have a default expression (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:1396..1397: error[DT0387]: a variable of protected type other cannot have an initial value (LRM 6.4.2.4)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type ip is access integer;
  type txt is file of character;
  type holder is record
    a : ip;
  end record;
  type holders is array (0 to 1) of holder;
  type store is protected
    procedure put (variable x : inout ip);
    procedure log (file f : txt);
    procedure keep (variable h : in holder);
    procedure keep_all (variable h : in holders);
    impure function take return ip;
    impure function take_all return holder;
  end protected;
  type other is protected
    procedure tick;
  end protected;
  procedure use_store (variable s : inout other := 0);
end;
package body p is
  type store is protected body
    variable self : store;
    procedure put (variable x : inout ip) is
    begin
    end;
    procedure log (file f : txt) is
    begin
    end;
    procedure keep (variable h : in holder) is
    begin
    end;
    procedure keep_all (variable h : in holders) is
    begin
    end;
    impure function take return ip is
    begin
      return null;
    end;
    impure function take_all return holder is
    begin
      return (a => null);
    end;
  end protected body;
  type other is protected body
    procedure tick is
      variable inner : other;
    begin
    end;
  end protected body;
  procedure use_store (variable s : inout other := 0) is
  begin
  end;
end;
entity e is
end;
use work.p.all;
architecture a of e is
  shared variable s : other := 1;
begin
end;
