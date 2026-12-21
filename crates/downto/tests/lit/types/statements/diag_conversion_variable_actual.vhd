-- A variable actual is a variable name (LRM 4.2.2.1). A type conversion of
-- a variable name, or a call of a function with one parameter on one, is a
-- conversion of that name only for a formal of mode in or inout (LRM
-- 6.5.7.1); for a formal of mode out, or a function with more parameters,
-- the whole expression is the actual. For a formal of mode inout, the
-- type of the formal must also be the type of the variable (LRM 6.5.7.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:582..592: error[DT0341]: the actual for variable parameter x must be a name of a variable (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:604..608: error[DT0341]: the actual for variable parameter x must be a name of a variable (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:620..630: error[DT0341]: r is of type real, not integer: a formal of mode inout, such as variable parameter x, must be of the type of its actual (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:642..646: error[DT0341]: r is of type real, not integer: a formal of mode inout, such as variable parameter x, must be of the type of its actual (LRM 6.5.7.1)
-- FILE: t.vhd
entity e is
end entity e;

architecture a of e is
  procedure take(variable x : in integer) is
  begin
  end procedure;

  procedure give(variable x : out integer) is
  begin
    x := 1;
  end procedure;

  procedure swap(variable x : inout integer) is
  begin
    x := 1;
  end procedure;

  function g(r : real; k : integer := 0) return integer is
  begin
    return integer(r) + k;
  end function;

  function h(r : real) return integer is
  begin
    return integer(r);
  end function;
begin
  p : process is
    variable r : real := 1.0;
  begin
    take(integer(r));
    give(integer(r));
    take(g(r));
    swap(integer(r));
    swap(h(r));
    wait;
  end process p;
end architecture a;
