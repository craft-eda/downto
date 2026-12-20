-- Component, entity and configuration instances; a bare name is ambiguous.
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label u1 instance
-- CHECK-NEXT: 1 label u2 instance
-- CHECK-NEXT: 2 label u3 instance
-- CHECK-NEXT: 3 label u4 instance
-- CHECK-NEXT: 4 label u5 instance
-- CHECK-NEXT: 5 label u6 instance-or-call
-- CHECK-NEXT: 6 signal s : (subtype bit)
-- CHECK-NEXT: 7 signal t : (subtype bit)
-- CHECK-NEXT: 8 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: u1: instance comp generic map ((=> w 4)) port map ((=> a s) (=> b open))
-- CHECK-NEXT: u2: instance component comp port map (s t)
-- CHECK-NEXT: u3: instance entity work.leaf(rtl) port map ((=> x s))
-- CHECK-NEXT: u4: instance entity work.leaf
-- CHECK-NEXT: u5: instance configuration work.cfg
-- CHECK-NEXT: u6: instance-or-call comp
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  u1 : comp generic map (w => 4) port map (a => s, b => open);
  u2 : component comp port map (s, t);
  u3 : entity work.leaf(rtl) port map (x => s);
  u4 : entity work.leaf;
  u5 : configuration work.cfg;
  u6 : comp;
end architecture;
