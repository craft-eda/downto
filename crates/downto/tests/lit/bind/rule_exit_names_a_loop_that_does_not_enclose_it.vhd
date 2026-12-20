-- The loop label of an exit or next statement shall denote a loop that
-- encloses the statement (LRM 10.11, 10.12).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 156..158 l1 -> work.e(a).process#1.l1@label
-- CHECK: 171..173 l2 -> work.e(a).process#1.l2@label
-- CHECK: e.vhd:156..158: error[DT0218]: l1 denotes a loop that does not enclose this statement
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  process
  begin
    l1 : for i in 0 to 1 loop
    end loop;
    l2 : for j in 0 to 1 loop
      exit l1;
      next l2;
    end loop;
    wait;
  end process;
end architecture;
