-- An alias of an enumeration type declares an alias of each literal right
-- after it (LRM 6.6.3 c), so in the region of the alias and not in that of
-- the type. A function of the same profile in an inner region hides it, and
-- it hides one of an outer region (LRM 12.3), wherever the type is declared
-- and whether or not a use clause names the literal too (LRM 12.4 a).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: work.e(outer) architecture t.vhd
-- CHECK: a : work.q.t via work.e(outer).a
-- CHECK: a : work.q.t via work.q.a
-- CHECK: work.p package body t.vhd
-- CHECK: a : work.p.x.y.t via work.p(body).g.a
-- CHECK: work.r package body t.vhd
-- CHECK: a : work.r.x.y.t via work.r(body).g.a
-- CHECK: work.s package body t.vhd
-- CHECK: a : work.s.x.y.z.t via work.s(body).g.a
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  package x is
    package y is
      type t is (a, b);
    end package;
  end package;
  alias tt is x.y.t;
  function g return tt;
end package;
package body p is
  function g return tt is
    function a return tt is
    begin
      return b;
    end function;
  begin
    return a;
  end function;
end package body;
package r is
  package x is
    package y is
      type t is (a, b);
    end package;
  end package;
  use x.y.all;
  alias tt is x.y.t;
  function g return tt;
end package;
package body r is
  function g return tt is
    function a return tt is
    begin
      return b;
    end function;
  begin
    return a;
  end function;
end package body;
package s is
  package x is
    package y is
      package z is
        type t is (a, b);
      end package;
    end package;
  end package;
  subtype st is x.y.z.t;
  alias tt is st;
  function g return tt;
end package;
package body s is
  function g return tt is
    function a return tt is
    begin
      return b;
    end function;
  begin
    return a;
  end function;
end package body;
package q is
  type t is (a, b);
end package;
entity e is
end entity;
architecture outer of e is
  function a return work.q.t is
  begin
    return work.q.b;
  end function;
begin
  l : block is
    use work.q.all;
    constant outside : work.q.t := a;
    alias tt is work.q.t;
    constant inside : work.q.t := a;
  begin
  end block;
end architecture;
