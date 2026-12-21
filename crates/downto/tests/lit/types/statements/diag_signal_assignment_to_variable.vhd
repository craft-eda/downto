-- The target of a signal assignment, force or release denotes a signal
-- (LRM 10.5.2.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:117..126: error[DT0335]: v is a variable: the target of a signal assignment must be a signal (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:131..140: error[DT0335]: c is a constant: the target of a signal assignment must be a signal (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:145..160: error[DT0335]: v is a variable: the target of a force assignment must be a signal (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:165..178: error[DT0335]: v is a variable: the target of a release assignment must be a signal (LRM 10.5.2.1)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  constant c : bit := '0';
begin
  process
    variable v : bit;
  begin
    v <= '1';
    c <= '1';
    v <= force '1';
    v <= release;
    wait;
  end process;
end;
