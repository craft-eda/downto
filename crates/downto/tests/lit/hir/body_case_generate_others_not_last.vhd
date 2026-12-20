-- 'others' must be the only choice of the last case generate alternative or selected waveform.
-- RUN: not downto hir --bodies --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label k case-generate
-- CHECK-NEXT: 1 signal s : (subtype bit)
-- CHECK-NEXT: 2 signal t : (subtype bit)
-- CHECK-NEXT: 3 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: alternative
-- CHECK-NEXT: alternative
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: k: case-generate v
-- CHECK-NEXT: when others
-- CHECK-NEXT: when "0000"
-- CHECK-NEXT: signal-assign s select v
-- CHECK-NEXT: ['0'] when others
-- CHECK-NEXT: ['1'] when "0000"
-- CHECK-NEXT: e.vhd:142..148: error[DT0112]: 'others' must be the only choice of the last alternative
-- CHECK-NEXT: e.vhd:217..223: error[DT0112]: 'others' must be the only choice of the last alternative
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  k : case v generate
    when others =>
    when "0000" =>
  end generate;
  with v select s <= '0' when others, '1' when "0000";
end architecture;
