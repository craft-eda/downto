-- Inside a subprogram its name denotes the subprogram, and in an instance
-- of it the instance, which is no uninstantiated subprogram (LRM 4.4): an
-- instantiation there of the enclosing subprogram, at any depth and
-- whether or not a declaration stands apart from the body, has nothing to
-- instantiate. subprogram_instantiated_beside_itself.vhd is the
-- twin.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:218..219: error[DT0354]: h is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated subprogram (LRM 4.4)
-- CHECK-NEXT: t.vhd:386..387: error[DT0354]: f is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated subprogram (LRM 4.4)
-- CHECK-NEXT: t.vhd:538..539: error[DT0354]: p is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated subprogram (LRM 4.4)
-- CHECK-NOT: error
-- FILE: t.vhd
package u is
  function h generic (n : integer) parameter (x : integer) return integer;
end package;
package body u is
  function h generic (n : integer) parameter (x : integer) return integer is
    function g is new h generic map (n => 1);
  begin
    return g(x) + n;
  end function;
  function f generic (n : integer) parameter (x : integer) return integer is
    function g is new f generic map (n => 1);
  begin
    return g(x) + n;
  end function;
  procedure p generic (n : integer) is
    procedure q is
      procedure r is new p generic map (n => 1);
    begin
      r;
    end procedure;
  begin
    q;
  end procedure;
end package body;
