-- A generic subprogram can be instantiated in another subprogram, one of
-- the same designator included, which overloads it, and call itself in its
-- body, where its name denotes the instance (LRM 4.4, 4.5.1).
-- diag_subprogram_instantiated_inside_itself.vhd is the twin.
-- RUN: downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package u is
end package;
package body u is
  function f generic (n : integer) parameter (x : integer) return integer is
  begin
    if x = 0 then
      return n;
    end if;
    return f(x - 1);
  end function;
  function f (b : bit) return integer is
    function g is new f [integer return integer] generic map (n => 1);
  begin
    return g(2);
  end function;
  procedure p is
    function g is new f [integer return integer] generic map (n => 1);
  begin
    assert g(1) = 1;
  end procedure;
end package body;
