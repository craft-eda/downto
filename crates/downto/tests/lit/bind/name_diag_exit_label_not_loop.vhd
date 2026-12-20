-- The label in an exit statement shall denote a loop statement (LRM 10.12);
-- the label of an if statement inside the loop is the wrong kind.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 100..104 true -> std.standard.true@literal
-- CHECK-NEXT: 123..124 b -> work.e(a).process#1.b@label
-- CHECK-NEXT: e.vhd:123..124: error[DT0218]: b denotes label b, not a loop label
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  process is
  begin
    l : loop
      b : if true then
        exit b;
      end if;
    end loop;
    wait;
  end process;
end architecture;
