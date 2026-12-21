-- An impure function may return an access type, and a pure function a
-- type without access subelements (LRM 4.2.1).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type ip is access integer;
  type holder is record
    a : ip;
  end record;
  impure function mk return ip;
  impure function wrap return holder;
  function count return natural;
end;
package body p is
  impure function mk return ip is
  begin
    return new integer'(1);
  end;
  impure function wrap return holder is
  begin
    return (a => null);
  end;
  function count return natural is
  begin
    return 0;
  end;
end;
