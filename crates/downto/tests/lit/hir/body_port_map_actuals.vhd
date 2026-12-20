-- Port map actuals may be expressions, open, or inertial.
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label u statement
-- CHECK-NEXT: 1 signal s : (subtype bit)
-- CHECK-NEXT: 2 signal t : (subtype bit)
-- CHECK-NEXT: 3 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: u: instance entity work.leaf port map ((=> a (and s t)) (=> b (inertial t)) (=> c open) (=> (apply d 0) s) (=> (apply conv e) v))
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  u : entity work.leaf port map (a => s and t, b => inertial t, c => open, d(0) => s, conv(e) => v);
end architecture;
