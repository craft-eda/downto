-- A signature with a generic of the subprogram around it matches that subprogram
-- and those its body declares, also where the subprogram has a separate
-- declaration, whose generics are the same (LRM 4.5.3, 4.10, 6.6.3). A homograph
-- in the body is the one it denotes (LRM 12.3).
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: again(x, n - 1) : std.standard.integer via work.e(a).f
-- CHECK: inner(x) : std.standard.integer via work.e(a).g.g
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end entity;
architecture a of e is
  function f generic (type t) parameter (x : t; n : natural) return integer;
  function f generic (type t) parameter (x : t; n : natural) return integer is
    alias again is f [t, natural return integer];
  begin
    if n = 0 then return 1; end if;
    return again(x, n - 1);
  end function;
  function g generic (type t) parameter (x : t) return integer;
  function g generic (type t) parameter (x : t) return integer is
    function g (x : t) return integer is begin return 2; end function;
    alias inner is g [t return integer];
  begin
    return inner(x);
  end function;
begin
end architecture;
