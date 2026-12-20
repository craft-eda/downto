-- Sequential signal assignments with delay mechanisms and waveforms.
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
-- CHECK-NEXT: signal-assign s <= ['1']
-- CHECK-NEXT: signal-assign s transport <= [(after '0' (phys 1 ns))]
-- CHECK-NEXT: signal-assign s reject (phys 2 ns) inertial <= [(after '1' (phys 3 ns)) (after '0' (phys 4 ns))]
-- CHECK-NEXT: signal-assign s inertial <= [t]
-- CHECK-NEXT: signal-assign (apply v 0) <= unaffected
-- CHECK-NEXT: signal-assign (aggregate s t) <= [(apply v (downto 1 0))]
-- CHECK-NEXT: wait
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
    s <= '1';
    s <= transport '0' after 1 ns;
    s <= reject 2 ns inertial '1' after 3 ns, '0' after 4 ns;
    s <= inertial t;
    v(0) <= unaffected;
    (s, t) <= v(1 downto 0);
    wait;
  end process;
end architecture;
