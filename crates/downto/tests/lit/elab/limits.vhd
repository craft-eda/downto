-- Within the limits of depth and instance count, every instance is
-- elaborated; the root is at depth 0 and counts as an instance.
-- RUN: downto elab --max-depth 2 --max-instances 7 --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   m0: work.mid(a)
-- CHECK-NEXT:     l0: work.leaf(a)
-- CHECK-NEXT:     l1: work.leaf(a)
-- CHECK-NEXT:   m1: work.mid(a)
-- CHECK-NEXT:     l0: work.leaf(a)
-- CHECK-NEXT:     l1: work.leaf(a)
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
