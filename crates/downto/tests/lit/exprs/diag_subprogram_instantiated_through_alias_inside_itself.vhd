-- An alias of a subprogram denotes the subprogram (LRM 6.6.3), whether the
-- alias stands inside it, beside it or names another alias. So inside the
-- subprogram an instantiation that names it through one has nothing to
-- instantiate (LRM 4.4), and one of a subprogram without generics names no
-- uninstantiated subprogram.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:365..371: error[DT0354]: beside is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated subprogram (LRM 4.4)
-- CHECK-NEXT: t.vhd:417..423: error[DT0354]: inside is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated subprogram (LRM 4.4)
-- CHECK-NEXT: t.vhd:469..474: error[DT0354]: again is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated subprogram (LRM 4.4)
-- CHECK-NEXT: t.vhd:716..721: error[DT0354]: other is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NOT: error
-- FILE: t.vhd
package u is
  function h generic (n : integer) parameter (x : integer) return integer;
  alias beside is h [integer return integer];
end package;
package body u is
  function h generic (n : integer) parameter (x : integer) return integer is
    alias inside is h [integer return integer];
    alias again is inside [integer return integer];
    function g1 is new beside generic map (n => 1);
    function g2 is new inside generic map (n => 1);
    function g3 is new again generic map (n => 1);
  begin
    return g1(x) + g2(x) + g3(x) + n;
  end function;
  function plain (x : integer) return integer is
  begin
    return x;
  end function;
  alias other is plain [integer return integer];
  function g4 is new other generic map (1);
end package body;
