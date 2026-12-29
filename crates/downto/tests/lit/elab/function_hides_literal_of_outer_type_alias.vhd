-- The function in the block hides the literal that the alias in the entity
-- declares (LRM 6.6.3 c, 12.3). The literal the use clause names is not made
-- directly visible beside the function (LRM 12.4 a).
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: constant c : t = b
-- CHECK-NOT: error
-- FILE: t.vhd
package q is
  package x is
    package y is
      type t is (a, b);
    end package;
  end package;
end package;
use work.q.x.y.all;
entity e is
  alias tt is work.q.x.y.t;
end entity;
architecture r of e is
begin
  l : block is
    function a return tt is
    begin
      return b;
    end function;
    constant c : tt := a;
  begin
  end block;
end architecture;
