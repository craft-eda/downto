-- External names keep their class, path kind, segments and subtype.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 alias a is (external signal .tb.dut.s (subtype bit))
-- CHECK-NEXT: 1 alias b is (external constant ^.^.c (subtype integer))
-- CHECK-NEXT: 2 alias c is (external variable @lib.pkg.v (subtype integer))
-- CHECK-NEXT: 3 alias d is (external signal dut.gen(1).s (subtype bit_vector (index (downto 7 0))))
-- CHECK-NEXT: 4 alias e is (external signal ^.s (subtype bit))
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  alias a is <<signal .tb.dut.s : bit>>;
  alias b is <<constant ^.^.c : integer>>;
  alias c is <<variable @lib.pkg.v : integer>>;
  alias d is <<signal dut.gen(1).s : bit_vector(7 downto 0)>>;
  alias e is <<signal ^.s : bit>>;
end package;
