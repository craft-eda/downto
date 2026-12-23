-- The resolution function named in a subtype indication is a name of the
-- package that declares the subtype, so p naming work.q.res and q aliasing
-- work.p.k form a cycle (LRM 13.5, DT0211). Neither looks into the other,
-- and p keeps its own classes: k is locally static with a locally static
-- subtype.
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype rb : subtype local
-- CHECK-NEXT: constant k : local subtype local
-- CHECK: t.vhd:127..128: error[DT0211]: circular dependency: work.p -> work.q -> work.p
-- CHECK-NOT: error
-- FILE: t.vhd
package q is
  function res (v : bit_vector) return bit;
  alias a is work.p.k;
end package;
package p is
  subtype rb is work.q.res bit;
  constant k : rb := '1';
end package;
