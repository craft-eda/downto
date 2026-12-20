-- Concurrent signal assignments: simple, conditional, selected, guarded and postponed.
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label c statement
-- CHECK-NEXT: 1 label b block
-- CHECK-NEXT: 2 signal s : (subtype bit)
-- CHECK-NEXT: 3 signal t : (subtype bit)
-- CHECK-NEXT: 4 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: block b
-- CHECK-NEXT: 0 signal guard : boolean implicit
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: signal-assign s <= [(after t (phys 1 ns))]
-- CHECK-NEXT: c: signal-assign s
-- CHECK-NEXT: ['1'] when (= t '1')
-- CHECK-NEXT: ['0'] else
-- CHECK-NEXT: signal-assign s select v
-- CHECK-NEXT: ['1'] when "0000"
-- CHECK-NEXT: ['0'] when others
-- CHECK-NEXT: b: block guard (= t '1')
-- CHECK-NEXT: signal-assign s guarded <= ['1']
-- CHECK-NEXT: postponed signal-assign s <= [t]
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  s <= t after 1 ns;
  c : s <= '1' when t = '1' else '0';
  with v select s <= '1' when "0000", '0' when others;
  b : block (t = '1') begin
    s <= guarded '1';
  end block;
  postponed s <= t;
end architecture;
