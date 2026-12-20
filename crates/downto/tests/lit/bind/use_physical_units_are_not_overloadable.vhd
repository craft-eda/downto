-- Only subprograms and enumeration literals are overloadable (LRM 4.5.3,
-- 12.3): two physical units of one name made visible by use clauses hide
-- each other.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture e.vhd
-- CHECK-NEXT: 227..228 e -> work.e@entity
-- CHECK-NEXT: 247..250 len -> work.p.len@type
-- CHECK-NEXT: 256..259 foo -> unresolved
-- CHECK: e.vhd:256..259: error[DT0207]: foo is ambiguous: use clauses make unit work.p.foo and unit work.q.foo visible, which hide each other
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  type len is range 0 to 10 units foo; end units;
end package;
package q is
  type size is range 0 to 10 units foo; end units;
end package;
use work.p.all;
use work.q.all;
entity e is
end entity;
architecture a of e is
  constant c : len := 1 foo;
begin
end architecture;
