-- The target of a simple release assignment is not an aggregate (LRM
-- 10.5.2.1); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 91..99 (s0, s1) : error
-- CHECK-NEXT: 92..94 s0 : deferred (context)
-- CHECK-NEXT: 96..98 s1 : deferred (context)
-- CHECK-NEXT: t.vhd:91..99: error[DT0321]: the target of a simple release assignment must not be an aggregate
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal s0, s1 : bit;
begin
  process
  begin
    (s0, s1) <= release;
    wait;
  end process;
end;
