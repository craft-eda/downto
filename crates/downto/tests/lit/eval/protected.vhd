-- Objects of a protected type declared in an evaluated call are created by
-- elaborating the declarations of the protected type body (LRM 14.4.2.5,
-- 5.6.3): `count` starts at 10. A method is called by a selected name
-- whose prefix denotes the object (8.3, 5.6.2), and a method calls another
-- method of the same object without a prefix (`twice`). Two objects have
-- separate state (`apart`); an object passed to a variable parameter is
-- the same object in the callee (`passed`). A call that uses a shared
-- variable is not evaluated: its state belongs to elaboration
-- (`protected`). A type declared in a protected type body stays deferred.
-- NVC 1.23.1 and GHDL 6.1.0 give the same values, and 11 for `c_shared`.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT:   type work.p(body).stack.store : deferred (protected)
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.c_count = 215
-- CHECK-NEXT:   constant work.u.c_apart = 111010
-- CHECK-NEXT:   constant work.u.c_reversed = 54321
-- CHECK-NEXT:   constant work.u.c_passed = 22
-- CHECK-NEXT:   constant work.u.c_shared : deferred (protected)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type counter is protected
    procedure add(n : integer := 1);
    impure function get return integer;
    procedure twice(n : integer);
  end protected;
  type stack is protected
    procedure push(v : integer);
    impure function pop return integer;
    impure function depth return natural;
  end protected;
  impure function count return integer;
  impure function apart return integer;
  impure function shared_count return integer;
  impure function reversed return integer;
  procedure feed(variable c : inout counter; n : integer);
  impure function passed return integer;
end package;
package body p is
  type counter is protected body
    variable c : integer := 10;
    procedure add(n : integer := 1) is
    begin
      c := c + n;
    end procedure;
    impure function get return integer is
    begin
      return c;
    end function;
    -- A method calls another method of the same object without a prefix.
    procedure twice(n : integer) is
    begin
      add(n);
      add(n);
    end procedure;
  end protected body;
  type stack is protected body
    type store is array (1 to 8) of integer;
    variable items : store;
    variable top : natural := 0;
    procedure push(v : integer) is
    begin
      top := top + 1;
      items(top) := v;
    end procedure;
    impure function pop return integer is
    begin
      top := top - 1;
      return items(top + 1);
    end function;
    impure function depth return natural is
    begin
      return top;
    end function;
  end protected body;
  -- The declarations of the protected body are elaborated when the object
  -- is: C starts at 10.
  impure function count return integer is
    variable k : counter;
  begin
    k.add;
    k.add(4);
    k.twice(100);
    return k.get;
  end function;
  -- Two objects of one protected type have separate state.
  impure function apart return integer is
    variable a, b : counter;
  begin
    a.add(1);
    b.add(1000);
    return a.get * 10000 + b.get;
  end function;
  impure function reversed return integer is
    variable s : stack;
    variable r : integer := 0;
  begin
    for i in 1 to 5 loop
      s.push(i);
    end loop;
    while s.depth > 0 loop
      r := r * 10 + s.pop;
    end loop;
    return r;
  end function;
  procedure feed(variable c : inout counter; n : integer) is
  begin
    c.add(n);
  end procedure;
  -- An object passed to a procedure is the same object in the callee.
  impure function passed return integer is
    variable k : counter;
  begin
    feed(k, 5);
    feed(k, 7);
    return k.get;
  end function;
  shared variable tally : counter;
  -- A shared variable is not evaluated: a call that uses one defers.
  impure function shared_count return integer is
  begin
    tally.add(1);
    return tally.get;
  end function;
end package body;
use work.p.all;
package u is
  constant c_count : integer := count;
  constant c_apart : integer := apart;
  constant c_reversed : integer := reversed;
  constant c_passed : integer := passed;
  constant c_shared : integer := shared_count;
end package;
