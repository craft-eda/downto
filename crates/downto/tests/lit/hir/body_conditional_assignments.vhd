-- Conditional signal and variable assignments in sequential code.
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
-- CHECK-NEXT: 0 variable x : (subtype integer)
-- CHECK-NEXT: signal-assign s
-- CHECK-NEXT: ['1'] when (= t '1')
-- CHECK-NEXT: ['0'] else
-- CHECK-NEXT: signal-assign s
-- CHECK-NEXT: [(after '1' (phys 1 ns))] when (= t '1')
-- CHECK-NEXT: unaffected else
-- CHECK-NEXT: variable-assign x
-- CHECK-NEXT: 1 when (= t '1')
-- CHECK-NEXT: 2 when (= s '1')
-- CHECK-NEXT: 3 else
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
    variable x : integer;
  begin
    s <= '1' when t = '1' else '0';
    s <= '1' after 1 ns when t = '1' else unaffected;
    x := 1 when t = '1' else 2 when s = '1' else 3;
    wait;
  end process;
end architecture;
