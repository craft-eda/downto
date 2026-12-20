-- Assertions and reports keep condition, message and severity.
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
-- CHECK-NEXT: assert (= s '1')
-- CHECK-NEXT: assert false report "bad" severity error
-- CHECK-NEXT: report "note"
-- CHECK-NEXT: report "warn" severity warning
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
    assert s = '1';
    assert false report "bad" severity error;
    report "note";
    report "warn" severity warning;
    wait;
  end process;
end architecture;
