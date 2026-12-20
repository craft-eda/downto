-- PSL directives are kept as opaque statements next to the parser's DT0108.
-- RUN: not downto hir --bodies --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label c1 statement
-- CHECK-NEXT: 1 signal s : (subtype bit)
-- CHECK-NEXT: 2 signal t : (subtype bit)
-- CHECK-NEXT: 3 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: psl
-- CHECK-NEXT: c1: psl
-- CHECK-NEXT: e.vhd:113..119: error[DT0108]: PSL directives are not supported yet
-- CHECK-NEXT: e.vhd:147..152: error[DT0108]: PSL directives are not supported yet
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  assert always s -> next t;
  c1 : cover {s; t};
end architecture;
