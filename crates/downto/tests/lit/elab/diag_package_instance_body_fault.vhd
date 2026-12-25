-- The full declaration of a deferred constant whose value lies outside its
-- subtype is an error (LRM 14.4.2.5, 5.2.1) where elaboration finds it: once
-- for a package instance of a library, and at the instantiation in the block
-- for one declared there. What reads it has no value.
-- A subprogram of an instance runs in another design entity only when it
-- needs nothing of the block that declares the instance: fn there is a
-- function of that block, so the call has no value and is the warning
-- DT0470.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic w : positive = 4
-- CHECK-NEXT:   signal s1 : bit_vector(0 to 10)
-- CHECK-NEXT:   signal s2 : bit_vector(0 to 3)
-- CHECK-NEXT:   signal s3 : ?
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     signal l1 : bit_vector(0 to 6)
-- CHECK-NEXT:     signal l2 : ?
-- CHECK-NEXT: t.vhd:543..549: error[DT0400]: value -2 is outside the range 0 to 2147483647 of natural (in package @work.bad)
-- CHECK-NEXT: t.vhd:246..251: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:765..768: warning[DT0470]: fn is not called: it belongs to a package instance whose subprograms need the block that declares the instance, so the value is not known, in the call of f (in instance :top:u)
-- CHECK-NEXT: t.vhd:297..302: note: reported here
-- CHECK-NEXT: t.vhd:1085..1091: error[DT0400]: value -2 is outside the range 0 to 2147483647 of natural (in instance :top)
-- CHECK-NEXT: t.vhd:246..251: note: evaluation stopped here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (W : natural; function fn(n : natural) return natural);
  constant K : natural;
  constant R : natural;
  function f return natural;
end package;
package body g is
  constant K : natural := W + 1;
  constant R : natural := K - 5;
  function f return natural is begin return fn(K); end function;
end package body;
package pf is
  function dbl(n : natural) return natural;
end package;
package body pf is
  function dbl(n : natural) return natural is begin return 2 * n; end function;
end package body;
package bad is new work.g generic map (W => 2, fn => work.pf.dbl);

entity leaf is
  generic (package P is new work.g generic map (<>));
end entity;
architecture a of leaf is
  signal l1 : bit_vector(0 to P.K);
  signal l2 : bit_vector(0 to P.f);
begin
end architecture;
entity top is
  generic (W : positive := 4);
end entity;
architecture a of top is
  function loc(n : natural) return natural;
  function loc(n : natural) return natural is begin return n + W; end function;
  package p1 is new work.g generic map (W => W + 1, fn => loc);
  package p2 is new work.g generic map (W => W - 2, fn => loc);
  signal s1 : bit_vector(0 to p1.f);
  signal s2 : bit_vector(0 to work.bad.K);
  signal s3 : bit_vector(0 to work.bad.R);
begin
  u : entity work.leaf generic map (P => p1);
end architecture;
