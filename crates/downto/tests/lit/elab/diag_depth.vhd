-- An instance deeper than the depth limit is not elaborated, and each is
-- DT0434 at its instantiation, with its path.
-- RUN: not downto elab --max-depth 1 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   m0: work.mid(a)
-- CHECK-NEXT:     l0: not elaborated
-- CHECK-NEXT:     l1: not elaborated
-- CHECK-NEXT:   m1: work.mid(a)
-- CHECK-NEXT:     l0: not elaborated
-- CHECK-NEXT:     l1: not elaborated
-- CHECK-NEXT: t.vhd:148..157: error[DT0434]: this instance is at depth 2, deeper than the limit of 1 (in instance :top:m0:l0)
-- CHECK-NEXT: t.vhd:148..157: error[DT0434]: this instance is at depth 2, deeper than the limit of 1 (in instance :top:m1:l0)
-- CHECK-NEXT: t.vhd:173..182: error[DT0434]: this instance is at depth 2, deeper than the limit of 1 (in instance :top:m0:l1)
-- CHECK-NEXT: t.vhd:173..182: error[DT0434]: this instance is at depth 2, deeper than the limit of 1 (in instance :top:m1:l1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
end entity;
architecture a of leaf is
begin
end architecture;
entity mid is
end entity;
architecture a of mid is
begin
  l0 : entity work.leaf;
  l1 : entity work.leaf;
end architecture;
entity top is
end entity;
architecture a of top is
begin
  m0 : entity work.mid;
  m1 : entity work.mid;
end architecture;
entity loop_e is
end entity;
architecture a of loop_e is
begin
  again : entity work.loop_e;
end architecture;
