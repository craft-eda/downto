-- A subprogram and an alias of it made visible by two use clauses denote
-- one entity (LRM 12.4), so the call is not ambiguous.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 224..225 c : std.standard.integer
-- CHECK-NEXT: 229..233 f(1) : std.standard.integer via work.p.f
-- CHECK-NEXT: 231..232 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f(x : integer) return integer;
end;
package q is
  alias f is work.p.f [integer return integer];
end;
use work.p.all, work.q.all;
entity e is
end;
architecture a of e is
  signal c : integer;
begin
  c <= f(1);
end;
