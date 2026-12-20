-- The label in an exit statement must denote a loop statement (LRM 10.12);
-- a process label is the wrong kind.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 111..112 p -> work.e(a).p@label
-- CHECK-NEXT: e.vhd:111..112: error[DT0218]: p denotes label p, not a loop label
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  p : process
  begin
    for i in 0 to 3 loop
      exit p;
    end loop;
    wait;
  end process;
end architecture;
