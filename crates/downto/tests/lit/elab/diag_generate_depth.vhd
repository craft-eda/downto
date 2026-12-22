-- An instance in a generated block is one level below the instance that
-- holds the generate statement: the depth limit counts instances, not
-- blocks (DT0434).
-- RUN: not downto elab --max-depth 2 --top work.rec t.vhd 2>&1 | FileCheck %s
-- CHECK: rec: work.rec(a)
-- CHECK-NEXT:   generic n : natural = 0
-- CHECK-NEXT:   more: if generate, alternative 1
-- CHECK-NEXT:     again: work.rec(a)
-- CHECK-NEXT:       generic n : natural = 1
-- CHECK-NEXT:       more: if generate, alternative 1
-- CHECK-NEXT:         again: work.rec(a)
-- CHECK-NEXT:           generic n : natural = 2
-- CHECK-NEXT:           more: if generate, alternative 1
-- CHECK-NEXT:             again: not elaborated
-- CHECK-NEXT: t.vhd:134..142: error[DT0434]: this instance is at depth 3, deeper than the limit of 2 (in instance :rec:more:again:more:again:more:again)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity rec is
  generic (n : natural := 0);
end entity;
architecture a of rec is
begin
  more : if n < 10 generate
    again : entity work.rec generic map (n => n + 1);
  end generate;
end architecture;
