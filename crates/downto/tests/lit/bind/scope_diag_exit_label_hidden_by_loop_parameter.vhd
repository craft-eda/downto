-- A loop parameter of an inner loop hides an outer loop label of the same
-- name, so `exit l` inside the inner loop names the parameter, not the loop.
-- NVC and GHDL both reject it.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:140..141: error[DT0218]: l denotes loop-parameter l, not a loop label
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  process
  begin
    l : for i in 0 to 3 loop
      for l in 0 to 3 loop
        exit l;
      end loop;
    end loop l;
    wait;
  end process;
end architecture;
