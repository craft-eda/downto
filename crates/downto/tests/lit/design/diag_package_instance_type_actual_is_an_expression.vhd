-- An expression is no actual of a generic type of a package instance either
-- (LRM 6.3, 6.5.7.2), be it a type mark in parentheses, a literal, an operation
-- or a qualified expression. What an instance declares of that type is unknown
-- because of the error, also through another instance or an array type of the
-- package, with no warning beside it (DS-12).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the subtype of signal s0: error, DT0350 at t.vhd:209..214: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: unknown 1: the subtype of signal s1: error, DT0350 at t.vhd:263..264: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: unknown 2: the subtype of signal s2: error, DT0350 at t.vhd:313..318: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: unknown 3: the subtype of signal s3: error, DT0350 at t.vhd:367..376: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: unknown 4: the subtype of signal s4: error, DT0350 at t.vhd:263..264: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: unknown 5: the subtype of signal s5: error, DT0350 at t.vhd:263..264: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK: signal s0 : unknown 0
-- CHECK-NEXT: signal s1 : unknown 1
-- CHECK-NEXT: signal s2 : unknown 2
-- CHECK-NEXT: signal s3 : unknown 3
-- CHECK-NEXT: signal s4 : unknown 4
-- CHECK-NEXT: signal s5 : unknown 5
-- CHECK-NOT: warning[
-- CHECK: t.vhd:209..214: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:263..264: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:313..318: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:367..376: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NOT: DT0
-- FILE: t.vhd
package gp is
  generic (type t);
  type pair is array (0 to 1) of t;
end package;
entity top is
end entity;
architecture a of top is
  constant k : integer := 1;
  package p0 is new work.gp generic map (t => (bit));
  package p1 is new work.gp generic map (t => 5);
  package p2 is new work.gp generic map (t => k + 1);
  package p3 is new work.gp generic map (t => bit'('0'));
  package p4 is new work.gp generic map (t => p1.t);
  signal s0 : p0.t;
  signal s1 : p1.t;
  signal s2 : p2.t;
  signal s3 : p3.t;
  signal s4 : p4.t;
  signal s5 : p1.pair;
begin
end architecture;
