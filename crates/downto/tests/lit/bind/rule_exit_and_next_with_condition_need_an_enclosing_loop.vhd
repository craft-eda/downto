-- Exit and next with a condition but no label must still be inside a loop;
-- the diagnostic points at the reserved word, not at the condition.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:104..108: error[DT0218]: an exit statement must be inside a loop
-- CHECK-NEXT: e.vhd:124..128: error[DT0218]: a next statement must be inside a loop
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  process
    variable done : boolean;
  begin
    exit when done;
    next when done;
    wait;
  end process;
end architecture;
