-- The generic map in the header of a subprogram is in the declarative
-- region of the subprogram, after its generics (LRM 4.2.1, 12.1, 12.2): j
-- there denotes the generic of the subprogram, which hides the constant of
-- the architecture, and is read after its own association gives it a value
-- (LRM 14.3.3.1). The generic list of an instantiation is not in scope in
-- its map (LRM 4.4), where j denotes the constant.
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: j -> work.e(a).f.j@
-- CHECK-NOT: error
-- CHECK: j -> work.e(a).j@constant
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end entity;
architecture a of e is
  constant j : integer := 5;
  function f
    generic (j : integer; k : integer)
    generic map (j => 1, k => j)
    parameter (x : integer) return integer is
  begin
    return x + k;
  end function;
  procedure u generic (j : integer) is
  begin
  end procedure;
  procedure v is new u generic map (j => j);
begin
end architecture;
