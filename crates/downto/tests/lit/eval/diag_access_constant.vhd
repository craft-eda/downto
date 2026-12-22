-- A constant cannot be of an access type (LRM 6.4.2.2, DT0311), so its
-- value is never kept: the access value of an allocator designates storage
-- of one evaluation alone (9.3.7). The constant is deferred (`typing`),
-- and so is each evaluation that reads it, so a call in another evaluation
-- never reads through it the object of its own allocator. `ok_own` is the
-- twin that reads its own allocator's object.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.bad_c : deferred (typing)
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.bad_read : deferred (typing)
-- CHECK-NEXT:   constant work.u.bad_null : deferred (typing)
-- CHECK-NEXT:   constant work.u.ok_own = 99
-- CHECK-NEXT: t.vhd:61..63: error[DT0311]: a constant cannot be of access type ip
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type ip is access integer;
  constant bad_c : ip := new integer'(3);
  function f return integer;
  function g return integer;
end package;
package body p is
  function f return integer is
    variable q : ip := new integer'(99);
  begin
    return bad_c.all;
  end function;
  function g return integer is
    variable q : ip := new integer'(99);
  begin
    return q.all;
  end function;
end package body;
use work.p.all;
package u is
  constant bad_read : integer := f;
  constant bad_null : boolean := bad_c = null;
  constant ok_own : integer := g;
end package;
