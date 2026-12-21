-- The target of a variable assignment denotes a variable (LRM 10.6.2.1):
-- not a constant, a generic or a loop parameter, which is a constant (LRM
-- 10.10).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:153..160: error[DT0335]: c is a constant: the target of a variable assignment must be a variable (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:165..172: error[DT0335]: g is a generic: the target of a variable assignment must be a variable (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:204..211: error[DT0335]: i is a loop parameter: the target of a variable assignment must be a variable (LRM 10.6.2.1)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (g : natural := 1);
end;
architecture a of e is
  constant c : natural := 0;
begin
  process
    variable v : natural;
  begin
    c := 1;
    g := 2;
    for i in 0 to 3 loop
      i := v;
    end loop;
    v := 3;
    wait;
  end process;
end;
