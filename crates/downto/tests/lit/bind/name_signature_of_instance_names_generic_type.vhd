-- A type mark of the signature in a subprogram instantiation denotes the
-- formal generic type of the uninstantiated subprogram named before it, which
-- hides the outer declaration of its name (LRM 4.4, 12.3 r). In the signature
-- of an alias, and for a name that no generic type has, it does not.
-- RUN: downto bind t.vhd | FileCheck %s
-- CHECK-NOT: error
-- CHECK: 156..157 f -> overloaded(2)
-- CHECK-NEXT: 159..160 t -> work.u.f[1].t@generic-type
-- CHECK-NEXT: 168..169 v -> work.u.f[1].v@generic-type
-- CHECK: 317..318 k -> overloaded(2)
-- CHECK-NEXT: 320..321 t -> work.u.t@type
-- CHECK: 359..360 k -> overloaded(2)
-- CHECK-NEXT: 362..363 t -> work.u.t@type
-- CHECK-NOT: error
-- FILE: t.vhd
package u is
  type t is (a, b);
  function f generic (type t; type v) parameter (x : t) return v;
  function f (x : t) return integer;
  function g is new f [t return v] generic map (bit, bit);
  function k generic (n : integer) parameter (x : t) return integer;
  function k (x : bit) return integer;
  alias al is k [t return integer];
  function i is new k [t return integer] generic map (1);
end package;
