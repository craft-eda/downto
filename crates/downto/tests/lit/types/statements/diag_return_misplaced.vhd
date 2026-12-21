-- A return statement stands only in a subprogram; in a procedure it has
-- no expression, in a function it has one (LRM 10.13).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:69..78: error[DT0339]: a return statement in a procedure cannot have an expression (LRM 10.13)
-- CHECK-NEXT: t.vhd:139..146: error[DT0339]: a return statement in a function must have an expression (LRM 10.13)
-- CHECK-NEXT: t.vhd:191..198: error[DT0339]: a return statement is allowed only within a function or procedure body (LRM 10.13)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  procedure p is
  begin
    return 1;
  end procedure;
  function f return integer is
  begin
    return;
  end function;
begin
  process
  begin
    return;
  end process;
end;
