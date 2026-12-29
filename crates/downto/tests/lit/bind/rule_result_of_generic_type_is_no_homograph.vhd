-- The result type of a subprogram can be its own generic type, which is not
-- the outer type of that name, so the two subprograms have different profiles
-- and are not homographs, in either order (LRM 4.2.1, 4.5.1, 12.3).
-- RUN: downto bind t.vhd | FileCheck %s
-- CHECK-NOT: error
-- CHECK: work.u package
-- CHECK-NOT: error
-- FILE: t.vhd
package u is
  type t is (a, b);
  function f generic (type t) parameter (x : integer) return t;
  function f (x : integer) return t;
  function g (x : integer) return t;
  function g generic (type t) parameter (x : integer) return t;
end package;
