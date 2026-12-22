-- A generic of an entity instance declared of a generic type of an
-- interface package, whose actual instance has no actual for that type,
-- has no known subtype in the instance (LRM 6.5.5, 6.5.7.2): its actual is
-- deferred and not judged, and the open port of that type is not reported;
-- the missing actual is reported once (DT0351).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: 318..333 (others => '1') : deferred (generic)
-- CHECK: t.vhd:58..64: error[DT0351]: generic e has no actual and no default (LRM 6.5.6.2)
-- CHECK-NOT: error[
-- FILE: t.vhd
package q is
  generic (type e);
end;
package qbad is new work.q;
entity pk is
  generic (package g is new work.q generic map (<>); constant c : g.e);
  port (p : out g.e);
end;
architecture a of pk is
begin
end;
entity top is
end;
architecture a of top is
begin
  u : entity work.pk generic map (g => work.qbad, c => (others => '1')) port map (p => open);
end;
