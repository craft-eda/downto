-- A call runs the body of the subprogram it calls (LRM 4.3), also where the
-- types of another overload have the same simple names (LRM 4.2, 4.5.1): called
-- directly, through an alias with a signature (LRM 4.5.3), as an operator, and
-- in another body. What a foreign one without a body gives is not known, not
-- what the body of the other gives (LRM 14.6).
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: constant work.e(a).c1 = 1
-- CHECK-NEXT: constant work.e(a).c2 = 2
-- CHECK-NEXT: constant work.e(a).c3 = 2
-- CHECK-NEXT: constant work.e(a).c4 = 10
-- CHECK-NEXT: constant work.e(a).c5 = 20
-- CHECK-NEXT: constant work.e(a).c6 = 21
-- CHECK-NOT: work.e(a).c7 =
-- CHECK: constant work.e(a).c8 = 4
-- CHECK-NEXT: constant work.e(a).c9 = 5
-- CHECK-NEXT: constant work.e(a).c10 = 6
-- FILE: t.vhd
package p1 is
  type t is (one, two);
end package;
package p2 is
  type t is (three, four);
end package;
package q is
  function k (x : work.p1.t) return integer;
  function k (x : work.p2.t) return integer;
end package;
package body q is
  function k (x : work.p2.t) return integer is begin return 6; end function;
  function k (x : work.p1.t) return integer is begin return 5; end function;
end package body;
entity e is
end entity;
architecture a of e is
  function f (x : work.p1.t) return integer;
  function f (x : work.p1.t) return integer is begin return 1; end function;
  function f (x : work.p2.t) return integer is begin return 2; end function;
  function "+" (x, y : work.p1.t) return integer;
  function "+" (x, y : work.p2.t) return integer is begin return 20; end function;
  function "+" (x, y : work.p1.t) return integer is begin return 10; end function;
  alias g is f [work.p2.t return integer];
  function h (x : work.p1.t) return integer is
  begin
    return f(x) + (work.p2.three + work.p2.four);
  end function;
  function m (x : work.p1.t) return integer;
  attribute foreign of m [work.p1.t return integer] : function is "m";
  function m (x : work.p2.t) return integer is begin return 4; end function;
  constant c1 : integer := f(work.p1.one);
  constant c2 : integer := f(work.p2.three);
  constant c3 : integer := g(work.p2.three);
  constant c4 : integer := work.p1.one + work.p1.two;
  constant c5 : integer := work.p2.three + work.p2.four;
  constant c6 : integer := h(work.p1.one);
  constant c7 : integer := m(work.p1.one);
  constant c8 : integer := m(work.p2.three);
  constant c9 : integer := work.q.k(work.p1.one);
  constant c10 : integer := work.q.k(work.p2.three);
begin
end architecture;
