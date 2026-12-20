-- A process body records its sensitivity list, all, or none.
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label p1 process
-- CHECK-NEXT: 1 label p2 process
-- CHECK-NEXT: 2 label p3 process
-- CHECK-NEXT: 3 label p4 process
-- CHECK-NEXT: 4 signal s : (subtype bit)
-- CHECK-NEXT: 5 signal t : (subtype bit)
-- CHECK-NEXT: 6 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: process p1
-- CHECK-NEXT: process p2
-- CHECK-NEXT: process p3
-- CHECK-NEXT: process p4
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: p1: process
-- CHECK-NEXT: p2: process
-- CHECK-NEXT: p3: process
-- CHECK-NEXT: p4: postponed process
-- CHECK-NEXT: body process p1
-- CHECK-NEXT: sensitivity s t
-- CHECK-NEXT: body process p2
-- CHECK-NEXT: sensitivity all
-- CHECK-NEXT: body process p3
-- CHECK-NEXT: wait
-- CHECK-NEXT: body process p4
-- CHECK-NEXT: sensitivity s
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  p1 : process (s, t) begin end process;
  p2 : process (all) begin end process;
  p3 : process begin wait; end process;
  p4 : postponed process (s) is begin end process;
end architecture;
