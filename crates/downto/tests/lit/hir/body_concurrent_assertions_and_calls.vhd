-- Concurrent assertions and procedure calls.
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label a statement
-- CHECK-NEXT: 1 label c statement
-- CHECK-NEXT: 2 signal s : (subtype bit)
-- CHECK-NEXT: 3 signal t : (subtype bit)
-- CHECK-NEXT: 4 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: assert (= s t) report "differ"
-- CHECK-NEXT: a: postponed assert (= s '1')
-- CHECK-NEXT: call (apply show s)
-- CHECK-NEXT: c: call (apply work.pkg.show t)
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  assert s = t report "differ";
  a : postponed assert s = '1';
  show(s);
  c : work.pkg.show(t);
end architecture;
