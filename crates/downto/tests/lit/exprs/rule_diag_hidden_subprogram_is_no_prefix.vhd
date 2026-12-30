-- A subprogram hides one of the same profile that is declared further out
-- (LRM 12.3), so its name no longer selects from the outer one around the
-- place (LRM 8.3). One of another profile hides nothing.
-- RUN: not downto exprs e.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error[
-- CHECK: e.vhd:287..288: error[DT0315]: no visible function g accepts no arguments
-- CHECK-NOT: error[
-- FILE: e.vhd
package p is
  function g (x : integer) return integer;
end package;
package body p is
  function g (x : integer) return integer is
    function h return integer is
      function g (y : integer) return integer is
      begin
        return y;
      end function;
    begin
      return g.x;
    end function;
    function i return integer is
      function g (y : bit) return integer is
      begin
        return 1;
      end function;
    begin
      return g.x;
    end function;
  begin
    return h + i;
  end function;
end package body;
