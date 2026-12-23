-- The resolution function named in a subtype indication is a name of the
-- package that declares the subtype, so p naming work.q.res and q aliasing
-- work.p.k form a cycle (LRM 13.5, DT0211). Neither looks into the other,
-- and p keeps its own classes: k is locally static with a locally static
-- subtype.
-- RUN: not downto static q.vhd p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: subtype rb : subtype local
-- CHECK-NEXT: constant k : local subtype local
-- CHECK: p.vhd:34..35: error[DT0211]: circular dependency: work.p -> work.q -> work.p
-- CHECK-NOT: error
-- FILE: q.vhd
package q is
  function res (v : bit_vector) return bit;
  alias a is work.p.k;
end package;
-- FILE: p.vhd
package p is
  subtype rb is work.q.res bit;
  constant k : rb := '1';
end package;
