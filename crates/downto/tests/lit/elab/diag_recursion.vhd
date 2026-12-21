-- A design entity that instantiates itself without end stops at the depth
-- limit: DT0434.
-- RUN: not downto elab --max-depth 3 --top work.loop_e t.vhd 2>&1 | FileCheck %s
-- CHECK: loop_e: work.loop_e(a)
-- CHECK-NEXT:   again: work.loop_e(a)
-- CHECK-NEXT:     again: work.loop_e(a)
-- CHECK-NEXT:       again: work.loop_e(a)
-- CHECK-NEXT:         again: not elaborated
-- CHECK-NEXT: t.vhd:405..416: error[DT0434]: this instance is at depth 4, deeper than the limit of 3 (in instance :loop_e:again:again:again:again)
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
