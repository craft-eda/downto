-- The label in a next statement must denote an enclosing loop (LRM 10.11);
-- an undeclared label is reported at the use.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 107..114 nowhere -> unresolved
-- CHECK-NEXT: e.vhd:107..114: error[DT0206]: no loop labelled nowhere encloses this statement
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  process
  begin
    for i in 0 to 1 loop
      next nowhere;
    end loop;
    wait;
  end process;
end architecture;
