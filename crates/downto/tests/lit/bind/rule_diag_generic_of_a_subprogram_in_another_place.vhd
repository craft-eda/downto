-- A generic of a subprogram is the same one in the declaration and in the body
-- where it has the same place in the generic list. A body that names it
-- otherwise does not conform to the declaration (LRM 4.10); one whose parameter
-- is of another generic does not complete it (LRM 4.3).
-- RUN: not downto bind g.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0221]: the body of f does not conform to its declaration
-- CHECK: error[DT0220]: function g has no body
-- CHECK-NOT: error
-- FILE: g.vhd
entity e is
end entity;
architecture a of e is
  function f generic (type t) parameter (x : t) return integer;
  function f generic (type u) parameter (x : u) return integer is
  begin
    return 1;
  end function;
  function g generic (type t; type u) parameter (x : t) return integer;
  type t is (one, two);
  function g generic (type t; type u) parameter (x : u) return integer is
  begin
    return 2;
  end function;
begin
end architecture;
