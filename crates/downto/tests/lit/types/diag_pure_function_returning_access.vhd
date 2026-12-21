-- A pure function may not return an access type or a type with an access
-- subelement (LRM 4.2.1): the declaration, not the body, is reported.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:150..152: error[DT0390]: a pure function cannot return a value of access type ip: declare it impure (LRM 4.2.1)
-- CHECK-NEXT: t.vhd:175..179: error[DT0390]: a pure function cannot return a value of type holder, which has an access subelement: declare it impure (LRM 4.2.1)
-- CHECK-NEXT: t.vhd:211..217: error[DT0390]: a pure function cannot return a value of type list, which has an access subelement: declare it impure (LRM 4.2.1)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type ip is access integer;
  type holder is record
    a : ip;
  end record;
  type list is array (natural range <>) of ip;
  function mk return ip;
  function wrap return holder;
  pure function all_of return list;
end;
package body p is
  function mk return ip is
  begin
    return null;
  end;
  function wrap return holder is
  begin
    return (a => null);
  end;
  pure function all_of return list is
  begin
    return (0 => null);
  end;
end;
