-- A name before `when` is the loop label and shall denote a loop statement
-- (LRM 10.11, 10.12), even when a condition follows.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:123..124: error[DT0218]: v denotes variable v, not a loop label
-- CHECK-NEXT: e.vhd:147..148: error[DT0218]: v denotes variable v, not a loop label
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  process
    variable v, done : boolean;
  begin
    loop
      exit v when done;
      next v when done;
    end loop;
    wait;
  end process;
end architecture;
