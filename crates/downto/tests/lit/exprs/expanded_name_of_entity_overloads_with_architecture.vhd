-- An entity and its architecture are one declarative region (LRM 12.1), so
-- the entity name as prefix gives the subprograms and literals of both (LRM
-- 8.3), and overload resolution chooses.
-- RUN: downto exprs e.vhd 2>&1 | FileCheck %s
-- CHECK: e.f(1) : std.standard.integer via work.e.f
-- CHECK: e.f('1') : std.standard.integer via work.e(a).f
-- CHECK: e.r : work.e.t
-- CHECK: e.r : work.e(a).u
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  type t is (r, g);
  function f (x : integer) return integer is
  begin
    return x;
  end function;
end entity;
architecture a of e is
  type u is (r, b);
  function f (x : bit) return integer is
  begin
    return 2;
  end function;
  constant i : integer := e.f(1);
  constant j : integer := e.f('1');
  constant v : t := e.r;
  constant w : u := e.r;
begin
end architecture;
