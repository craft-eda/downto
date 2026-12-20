-- Wait statements keep their sensitivity, condition and timeout clauses.
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 signal s : (subtype bit)
-- CHECK-NEXT: 1 signal t : (subtype bit)
-- CHECK-NEXT: 2 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: process
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: process
-- CHECK-NEXT: body process
-- CHECK-NEXT: wait
-- CHECK-NEXT: wait on s t
-- CHECK-NEXT: wait until (= s '1')
-- CHECK-NEXT: wait for (phys 10 ns)
-- CHECK-NEXT: wait on s until (= t '0') for (phys 1 ns)
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  process
  begin
    wait;
    wait on s, t;
    wait until s = '1';
    wait for 10 ns;
    wait on s until t = '0' for 1 ns;
  end process;
end architecture;
